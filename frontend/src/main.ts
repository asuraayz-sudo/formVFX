import { startApp } from './app/app';
import { loadWindowKey } from './engine/window-key';
import { startExtended } from './ui/extended';
import { startLanguage, startPageTranslator } from './ui/i18n';
import { startPlatform } from './ui/platform';
import { bootScale, syncScale } from './ui/ui-scale';

startPlatform();
bootScale();
void Promise.allSettled([startLanguage(), loadWindowKey(), syncScale()]).finally(() => {
  if (new URLSearchParams(location.search).has('extended')) startExtended();
  else startApp();
  startPageTranslator();
});
