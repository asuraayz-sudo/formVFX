from __future__ import annotations

import asyncio

from fastapi import APIRouter, HTTPException, Request

from .. import providers
from ..agent import tools
from ..engine import rpc as engine_rpc

router = APIRouter(tags=["assistant"])
STEPS = 12
SYSTEM = ("You are the assistant inside FormVFX, a motion graphics and visual effects compositor. Change the open project only through "
          "the tools you are given; each one runs one of FormVFX's own commands and every change undoes in one step. Answer in short, "
          "plain sentences and say what you changed. ")


async def _pref(key: str) -> object:
    value = await engine_rpc.execute("prefs.get", {"key": key}, "ui")
    return value.get("value") if isinstance(value, dict) and set(value) == {"value"} else value


async def _stored() -> tuple[dict, dict]:
    data = providers.normalised(await _pref("providers"))
    raw = await _pref("assistant")
    return data, {"enabled": bool(raw.get("enabled")) if isinstance(raw, dict) else False}


def _view(data: dict, assistant: dict) -> dict:
    return {"providers": data, "assistant": assistant, "keys": providers.key_views(data),
            "presets": [{"id": p.id, "name": p.name, "base_url": p.base_url, "local": p.local} for p in providers.PRESETS]}


@router.get("/api/providers")
async def read() -> dict:
    data, assistant = await _stored()
    return _view(data, assistant)


@router.put("/api/providers")
async def write(request: Request) -> dict:
    body = await request.json()
    data, assistant = await _stored()
    if "providers" in body:
        data = providers.normalised(body["providers"])
        try:
            providers.check(data)
        except providers.ProviderError as exc:
            raise HTTPException(400, str(exc)) from None
        await engine_rpc.execute("prefs.set", {"key": "providers", "value": data}, "ui")
    if isinstance(body.get("assistant"), dict):
        assistant = {"enabled": bool(body["assistant"].get("enabled"))}
        await engine_rpc.execute("prefs.set", {"key": "assistant", "value": assistant}, "ui")
    return _view(data, assistant)


@router.post("/api/providers/key")
async def set_key(request: Request) -> dict:
    body = await request.json()
    data, assistant = await _stored()
    if not providers.find(data, str(body.get("id") or "")):
        raise HTTPException(404, "no such provider")
    try:
        if body.get("key"):
            await asyncio.to_thread(providers.key_set, str(body["id"]), str(body["key"]))
        else:
            await asyncio.to_thread(providers.key_clear, str(body["id"]))
    except providers.ProviderError as exc:
        raise HTTPException(400, str(exc)) from None
    return _view(data, assistant)


@router.get("/api/providers/models")
async def list_models(id: str) -> dict:
    data, _ = await _stored()
    p = providers.find(data, id)
    if p is None:
        raise HTTPException(404, "no such provider")
    try:
        return {"models": await asyncio.to_thread(providers.models, p)}
    except providers.ProviderError as exc:
        raise HTTPException(502, str(exc)) from None


def _text(result: dict) -> str:
    parts = [c.get("text", "") if c.get("type") == "text" else f"[{c.get('type')}]" for c in result.get("content") or [] if isinstance(c, dict)]
    return ("Error: " if result.get("isError") else "") + "\n".join(parts)[:20000]


@router.post("/api/assistant")
async def ask(request: Request) -> dict:
    body = await request.json()
    question = str(body.get("question") or "").strip()
    if not question:
        raise HTTPException(400, "ask a question")
    data, assistant = await _stored()
    if not assistant["enabled"]:
        raise HTTPException(409, "The assistant is off. Turn it on in Preferences, Providers.")
    p = providers.find(data)
    specs = [{"name": t["name"], "description": t["description"][:1024], "schema": t["inputSchema"]} for t in tools.TOOLS]
    done: list[dict] = []
    try:
        talk = providers.Conversation(p, SYSTEM + tools.INSTRUCTIONS, question, specs)
        for _ in range(STEPS):
            text, calls = await asyncio.to_thread(talk.step)
            if not calls:
                return {"text": text, "steps": done, "provider": p["name"], "model": p["model"]}
            results = []
            for call in calls:
                result = await tools.call(call["name"], call["args"], "assistant")
                done.append({"tool": call["name"], "ok": not result.get("isError")})
                results.append((call, _text(result)))
            talk.answer(results)
    except providers.ProviderError as exc:
        raise HTTPException(502, str(exc)) from None
    return {"text": "Stopped after the most steps one question may take; ask again to go on.", "steps": done, "provider": p["name"], "model": p["model"]}
