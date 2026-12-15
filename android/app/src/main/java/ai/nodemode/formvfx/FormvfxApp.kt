package ai.nodemode.formvfx

import android.app.Application

class FormvfxApp : Application() {
    val engine: Engine by lazy { Engine(this) }
}
