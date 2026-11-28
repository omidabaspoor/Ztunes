# یادداشت بازیابی و بازسازی Ztunes

این پوشه نسخهٔ قابل‌ویرایش پروژهٔ دسکتاپی است که Setup ارسالی از آن ساخته شده و اکنون وارد مرحلهٔ بازسازی شده است.

## منشأ بازیابی

- نزدیک‌ترین پایهٔ کد: `fjenn/spotless`، تگ `v1.0.4-rc.5`
- کامیت پایه: `e1bdc7ec9d86841a3ff2a2b044abe3791466c013`
- پایهٔ بالادستی Spotless: پروژهٔ `SimoHypers/limusic`
- مجوز: `GPL-3.0-or-later`

نسخه، معماری Tauri/Rust/Svelte، صدها نام فرمان و ماژول، شناسه‌های داخلی و تنظیمات updater داخل فایل اجرایی با این پایه مطابقت دارند. تغییرات قابل اثبات Setup اصلی شامل نام `Ztunes`، متن Tray و نشان قرمز/مشکی Z بود.

## وضعیت بازسازی Foundation (نسخهٔ 1.1.0-alpha.1)

- نام محصول، پنجره، باینری و package دسکتاپ به **Ztunes** تغییر کرده است.
- شناسهٔ جدید برنامه `app.ztunes.desktop` است.
- نصب ویندوز برای هر دو قالب NSIS و MSI تنظیم شده است.
- `ztunes://` پروتکل اصلی است؛ `spotless://` و `encore://` فقط برای سازگاری با لینک‌های قدیمی پذیرفته می‌شوند.
- مهاجرت داده، ابتدا `app.spotless.desktop` و سپس `app.encore.desktop` را بررسی می‌کند و دیتابیس، دانلودها، تنظیمات، cache و مسیرهای ذخیره‌شده را بدون overwrite به مسیر جدید منتقل می‌کند.
- updater ارث‌رسیده و endpoint متعلق به پروژهٔ دیگر حذف شده است. کنترل update تا زمان ایجاد feed و امضای رسمی Ztunes غیرفعال است.
- همگام‌سازی دستگاه و UI مربوط به companion موبایل تا زمان وجود companion رسمی Ztunes مخفی است.
- رنگ اصلی رابط به signal red با مقدار `#ff4b4b` تغییر کرده و نشان نت صورتی با دیسک قرمز و Z مشکی جایگزین شده است.
- متن‌های کاربرمحور macOS تا حد امکان به واژگان Windows/PC/File Explorer تبدیل شده‌اند.
- attribution پروژه‌های Spotless و Limusic در About، Settings و metadata حفظ شده است.
- crateهای مخصوص iOS/UniFFI از workspace دسکتاپ خارج شده‌اند، اما فایل‌هایشان برای provenance حذف نشده‌اند.

## اعتبارسنجی فعلی

- `cargo check --workspace`: موفق
- تست‌های کتابخانهٔ برنامهٔ دسکتاپ: **۴۲ از ۴۲ پاس**
- `svelte-check`: **۰ خطا و ۰ هشدار**
- self-checkهای UI با Node.js 24: **۴۵ از ۴۵ پاس**
- production build فرانت‌اند: موفق
- فایل‌های JSON تنظیمات Tauri: معتبر

کامپایل test harness بسیار بزرگ `encore-core` در sandbox لینوکسی، حتی با یک job و بدون featureهای پیش‌فرض، هنگام link به محدودیت حافظه خورد. این مشکل پس از موفقیت `cargo check` رخ داد و خطای سورس گزارش نشد؛ اجرای کامل آن باید در CI ویندوز با RAM بیشتر تکرار شود.

## امنیت انتشار

Ztunes هنوز build عمومی نهایی نیست. پیش از انتشار باید:

1. build و smoke-test واقعی روی Windows 10 و Windows 11 انجام شود؛
2. EXE، MSI و NSIS با گواهی Code Signing پروژه امضا شوند؛
3. feed اختصاصی و امضاشدهٔ updater ایجاد و سپس feature update فعال شود؛
4. regression test مهاجرت با کپی واقعی دیتای نصب فعلی انجام شود؛
5. متن GPL، attribution و سورس متناظر هر release همراه انتشار باقی بماند.

## ساخت ویندوز

راهنمای پایه در `docs/BUILD-PLATFORMS.md` است. پروژه از Tauri 2، Rust، SvelteKit و `libmpv` استفاده می‌کند. فایل `libmpv-2.dll` باید طبق راهنما کنار build قرار گیرد. ساخت Installer واقعی باید روی Windows یا runner ویندوزی CI انجام شود.
