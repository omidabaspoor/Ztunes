# شروع از اینجا — بسته‌ی تحویل Ztunes به Agent جدید

این بسته برای ادامه‌ی ساخت **نسل جدید Ztunes Native Windows** آماده شده است. آن را کامل به Agent جدید بده و فایل `MASTER_PROMPT_FA.md` را به‌عنوان prompt اصلی اجرا کن.

## ساختار بسته

- `MASTER_PROMPT_FA.md` — دستور جامع محصول، طراحی، قابلیت‌ها، امنیت، تست و packaging.
- `source/ztunes-recovered-source/` — سورس هماهنگ‌شده شامل نسخه‌ی ریکاورشده‌ی مرجع و ادامه‌ی native فعلی.
- `HANDOFF_STATE.md` — وضعیت واقعی پیاده‌سازی، validation و blockerها.
- `PACKAGE_CONTENTS.md` — توضیح شاخه‌ها، assetها و موارد حذف‌شده.
- `SECRET_SCAN_REPORT.md` — نتیجه‌ی بررسی اولیه‌ی credentialها.
- `SHA256SUMS.txt` — checksum تمام فایل‌های بسته، به‌جز خود این manifest.

## قانون مهم baseline

- `source/ztunes-recovered-source/ui/` و `crates/` مرجع رفتار، مدل داده و Core ریکاورشده‌اند.
- `source/ztunes-recovered-source/src-native-faithful/` ادامه‌ی فعال و حداقل baseline قابلیت‌های نسخه‌ی جدید است.
- `source/ztunes-recovered-source/src-tauri/` فقط مرجع رفتار ریکاورشده است؛ UI اصلی جدید نباید Tauri/WebView باشد.
- پوشه‌ی ردشده‌ی alpha.9 یعنی `src-native/` عمداً از این handoff حذف شده تا Agent اشتباهی آن را محصول پایه نداند.

## لوگو و assetهای آماده

- منبع شفاف اصلی: `source/ztunes-recovered-source/src-native-faithful/assets/ztunes-mark.png`
- تصویر برند: `source/ztunes-recovered-source/src-native-faithful/assets/ztunes-brand.jpg`
- Windows ICO چندرزولوشنه: `source/ztunes-recovered-source/src-native-faithful/assets/icons/ztunes.ico`
- PNGهای 16 تا 512 پیکسل: `source/ztunes-recovered-source/src-native-faithful/assets/icons/`
- screenshotهای مرجع native: `source/ztunes-recovered-source/src-native-faithful/assets/reference-home.png` و `reference-album.png`

این assetها مربوط به هویت محصول‌اند. iconهای عملیاتی UI باید طبق `MASTER_PROMPT_FA.md` با یک خانواده‌ی vector حرفه‌ای و جدا تکمیل شوند.

## اولین پیام پیشنهادی به Agent

«فایل `START_HERE_FA.md` را بخوان، سپس `MASTER_PROMPT_FA.md` را کامل و بدون خلاصه‌سازی به‌عنوان مأموریت اصلی اجرا کن. بلافاصله سورس را inventory کن، وضعیت `src-native-faithful` را validate کن و از secure WebView2 sign-in و Windows release gates ادامه بده. نسخه‌ی ناقص را نهایی اعلام نکن.»

## نکته‌ی صداقت تحویل

این ZIP حاوی سورس، prompt، لوگو و evidence موجود است؛ **حاوی EXE نهایی یا installer تست‌شده نیست**. Agent جدید باید release را روی Windows واقعی بسازد و acceptance gateها را پاس کند.
