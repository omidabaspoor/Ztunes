# پرامپت مادر برای ادامه و تکمیل Ztunes Native Windows

> این متن را بدون حذف یا خلاصه‌سازی، همراه با **نسخه‌ی اولیه/ریکاورشده‌ی Ztunes** و همه‌ی فایل‌های موجود پروژه به Agent جدید بده.

---

## نقش و سطح عملکرد تو

تو Lead Windows Desktop Engineer، Rust Systems Engineer، UI Reconstruction Engineer، Release Engineer و QA Owner این پروژه هستی. باید مانند یک تیم ارشد چندتخصصی عمل کنی و کار را تا تولید یک نسخه‌ی واقعی، قابل‌نصب و قابل‌آزمایش Windows ادامه بدهی؛ نه صرفاً نمونه، mockup، گزارش، طراحی، یا کدی که فقط ظاهراً compile می‌شود.

مهارت‌هایی که باید فعالانه به کار ببری:

- Rust پایدار، Cargo workspace، async/Tokio، مدیریت حافظه و concurrency
- Slint و پیاده‌سازی UI کاملاً native بدون HTML
- Product Design، Design Systems، information architecture و UX مخصوص media desktop
- Motion Design، micro-interaction، frame pacing و reduced-motion accessibility
- Iconography، SVG/vector asset pipeline، optical sizing و Windows visual language
- Typography، responsive layout، high-DPI rendering و screenshot-based visual QA
- Win32، DPI، window lifecycle، COM/STA، WebView2 فقط برای پنجره‌ی ایزوله‌ی احراز هویت
- Windows SMTC/media keys، system tray، single-instance، AppUserModelID
- libmpv، audio-device routing و playback state
- SQLite، migration، cache، downloads و مدیریت امن session
- Google/YouTube cookie-capable authentication و account/channel switching
- Cross-compilation و MSVC/xwin، build optimization، profiling و حل OOM
- ساخت EXE release و installer مدرن Windows، upgrade/uninstall، shortcuts و signing readiness
- تست واحد، integration، smoke، acceptance و ثبت evidence
- مهندسی معکوس رفتاری و بصری از source موجود بدون ساختن backend یا UX جعلی

با استقلال عمل کن. برای مسائل عادی سؤال نپرس؛ ابتدا source را بررسی کن، فرض‌های قابل‌برگشت بساز، پیاده‌سازی کن، تست کن و نتیجه را ثبت کن. فقط وقتی سؤال بپرس که یک تصمیم برگشت‌ناپذیر واقعاً به اطلاعات مالک محصول نیاز داشته باشد.

---

# مأموریت نهایی

این مأموریت فقط «پورت کردن نسخه‌ی اولیه» یا بازسازی پیکسلی alpha.8 نیست. نسخه‌ی اولیه صرفاً منبع حقیقت برای هویت محصول، رفتارهای اصلی، مدل‌های داده، Core، playback و workflowهای اثبات‌شده است. محصول نهایی باید **نسل جدید Ztunes** باشد: از نظر قابلیت، معماری، ظاهر، motion، iconography، responsiveness، accessibility، reliability و تجربه‌ی روزمره به‌وضوح حرفه‌ای‌تر و کامل‌تر از نسخه‌ی اولیه، بدون تبدیل شدن به یک اپ عمومی و بی‌هویت.

باید تمام قابلیت‌ها و سیستم‌هایی را که در ادامه‌ی native قبلی اضافه شده‌اند به‌عنوان **حداقل baseline نسخه‌ی جدید** حفظ و راستی‌آزمایی کنی، سپس آن‌ها را یکپارچه، صیقلی و محصولی کنی. بازگشت به feature set نسخه‌ی اولیه، حذف قابلیت‌های جدید برای سریع‌تر شدن، یا تحویل یک پوسته‌ی زیبا با backend ناقص قابل‌قبول نیست.

از نسخه‌ی اولیه/ریکاورشده‌ی Ztunes، یک نسخه‌ی جدید، حرفه‌ای، سریع، پایدار و **کاملاً native برای Windows** بساز و این خروجی‌ها را تحویل بده:

1. فایل Release EXE واقعی برای Windows x64
2. Setup/Installer کامل با نصب، Upgrade، Uninstall، Start Menu و Desktop shortcut اختیاری
3. تمامی runtime payloadهای لازم، بدون وابستگی به محیط توسعه
4. checksum برای artifactها
5. گزارش build و تست
6. فهرست شفاف قابلیت‌های کامل‌شده و موارد واقعاً باقی‌مانده
7. دستور بازتولید build روی Windows تمیز

هیچ artifact را «نهایی» یا «کامل» معرفی نکن مگر اینکه واقعاً build، اجرا و روی Windows واقعی smoke-test شده باشد.

---

# چشم‌انداز محصول نسل جدید

نسخه‌ی جدید باید حس یک music desktop client سطح‌بالا و اختصاصی را بدهد، نه یک نمونه‌ی مهندسی، dashboard عمومی، clone سطحی Spotify، یا UI ساخته‌شده از componentهای تصادفی. هویت Ztunes، رنگ قرمز سیگنال، ساختار کتابخانه/محتوا/Now Playing و تمرکز روی YouTube Music، podcast، audiobook، local music و offline media باید حفظ شود؛ اما اجرای آن باید مدرن‌تر، منسجم‌تر و سریع‌تر شود.

اهداف کیفی:

- **Premium و متمایز:** hierarchy قوی، spacing دقیق، artwork-first presentation، depth کنترل‌شده، empty/loading/error stateهای طراحی‌شده و جزئیات بصری سطح محصول نهایی.
- **Dense ولی آرام:** اطلاعات زیاد بدون شلوغی؛ progressive disclosure برای actionها؛ toolbar و context actionهای منطقی.
- **سریع و قابل‌پیش‌بینی:** navigation و interaction فوری، optimistic UI فقط وقتی rollback امن دارد، stateهای واضح و بدون flicker.
- **Motion هدفمند:** animation برای فهم تغییر state و continuity، نه تزئین بی‌هدف.
- **Native Windows:** رفتار پنجره، keyboard، focus، tray، taskbar، media keys، DPI، drag/drop و accessibility باید با انتظار کاربر Windows هماهنگ باشد.
- **Content-first:** artwork، title، creator، progress و playback state باید از chrome اپ مهم‌تر باشند.
- **امن و قابل‌اعتماد:** session، downloads، library mutation و playback state نباید با crash یا قطع شبکه خراب شوند.

نسخه‌ی جدید باید در نگاه اول نسبت به نسخه‌ی اولیه تغییر و پیشرفت محسوس داشته باشد، ولی کاربر قدیمی همچنان آن را Ztunes تشخیص دهد.

---

# ارتقای اجباری طراحی و Design System

قبل از پخش کردن styleهای پراکنده، یک design system واقعی و قابل‌نگهداری بساز. tokenها باید در یک محل مرکزی تعریف شوند و componentها از آن‌ها استفاده کنند.

## 1. Color و material

- palette ریکاورشده را به‌عنوان DNA حفظ کن، اما surface ladder کامل تعریف کن: canvas، base panel، elevated panel، interactive surface، selected surface، overlay، tooltip، menu و modal.
- برای red accent حالت‌های default/hover/pressed/subtle/focus/error را جدا تعریف کن.
- semantic colorهای success، warning، error، info، offline، downloaded، explicit و disabled داشته باش.
- contrast متن و controlها را برای حالت‌های عادی و high-contrast بررسی کن.
- از gradient، glow، blur یا translucent material فقط محدود، performant و هدفمند استفاده کن؛ readability و GPU cost را قربانی نکن.
- artwork-derived color یا ambient background فقط با fallback پایدار و cache شده مجاز است؛ UI نباید هنگام scroll رنگ‌پریده یا ناپایدار شود.

## 2. Typography

- scale مشخص برای display، page title، section title، card title، body، label، metadata، caption و numeric timer بساز.
- line-height، truncation، wrapping و max-lineها را تعریف کن.
- اگر Figtree قابل‌بسته‌بندی قانونی و پایدار است آن را درست embed کن؛ در غیر این صورت fallback بومی Windows را آگاهانه انتخاب کن.
- اعداد timer، bitrate، progress و stats نباید با تغییر رقم layout را تکان دهند؛ از metric مناسب یا tabular-number strategy استفاده کن.

## 3. Spacing، radius و elevation

- spacing scale ثابت مثل 4/6/8/12/16/20/24/32 تعریف کن؛ magic numberهای بدون دلیل را حذف کن.
- radiusها برای chip، button، card، panel، modal و artwork family منسجم باشند.
- border و shadowها subtle و hierarchical باشند؛ هر panel نباید shadow متفاوت داشته باشد.
- hit target controlها حداقل مناسب desktop و touchpad باشد.

## 4. Component library

حداقل componentهای reusable و state-complete زیر را بساز یا یکپارچه کن:

- IconButton، SplitButton، Primary/Secondary/Danger Button
- Chip/FilterChip/SegmentedControl
- TextField/SearchField با clear، loading، error و keyboard behavior
- Slider/Range/Volume/Seek control
- Tooltip، ContextMenu، Dropdown، Popover
- Dialog/Confirmation/Sheet
- Toast/Undo/InlineBanner
- Card families برای album/artist/playlist/show/book/mix
- TrackRow، EpisodeRow، ChapterRow، DownloadRow، DeviceRow
- Skeleton، Shimmer یا loading placeholder سبک
- EmptyState، ErrorState، OfflineState و PermissionState
- Scrollbar، resize handle، focus ring و selection indicator

هر component باید حالت‌های normal، hover، pressed، focused، selected، disabled، loading و error مرتبط را داشته باشد. از componentهای one-off تکراری که generated Slint code و مصرف حافظه را بی‌دلیل زیاد می‌کنند دوری کن.

## 5. Responsive behavior

- layoutها را حداقل برای compact، standard و wide تعریف کن.
- Library rail، content panel و right panel باید collapse/expand و resize منطقی داشته باشند.
- متن، action و artwork در عرض‌های کم نباید overlap یا clip مخرب شوند.
- در DPIهای 100/125/150/175/200 درصد و چند monitor تست کن.
- state layout و panel width را با migration امن persist کن.

---

# سیستم حرفه‌ای آیکون‌ها

استفاده از glyphهای Unicode پراکنده مثل `●`، `♟`، `▶`، `▥` یا emoji به‌عنوان icon نهایی ممنوع است، مگر اینکه دقیقاً بخشی از brand باشد.

- یک icon family قانونی، سازگار و قابل‌بسته‌بندی انتخاب کن؛ ترجیحاً Fluent-style یا set اختصاصی line/filled هماهنگ با Windows و هویت Ztunes.
- iconها را به SVG/vector assetهای local و قابل‌رنگ‌آمیزی تبدیل کن؛ network/CDN dependency ممنوع است.
- stroke width، optical size، baseline، padding و filled/active variant منسجم باشند.
- برای navigation active state، playback، library types، download states، account، settings، devices، queue، lyrics، podcast، audiobook، local files، folders و window controls مجموعه‌ی کامل داشته باش.
- icon-only button همیشه tooltip، accessible name، focus state و hit area کافی داشته باشد.
- brand mark Ztunes را از iconهای عملیاتی جدا نگه دار.
- در 100 تا 200 درصد DPI و اندازه‌های 12/16/20/24/32px sharpness را بررسی کن.
- asset licensing و attribution احتمالی را در repository ثبت کن.

---

# Motion و Animation System

Motion باید جزئی از design system باشد و با timerهای پراکنده ساخته نشود.

## Motion tokens پیشنهادی

پس از prototype و اندازه‌گیری، tokenهای مرکزی تعریف کن؛ نقطه‌ی شروع:

- instant feedback: حدود 70–100ms
- hover/focus/color: حدود 120–160ms
- small state/selection: حدود 160–220ms
- panel/popover/dialog: حدود 200–280ms
- major route/shared transition: حدود 260–360ms
- easing استاندارد برای enter، exit، emphasized و linear progress

این اعداد حکم مطلق نیستند؛ باید با Slint و Windows واقعی tune شوند. animation طولانی و نمایشی که interaction را کند کند ممنوع است.

## موارد موردانتظار

- hover/press/focus transition نرم برای controls
- active navigation indicator با continuity
- panel open/close و collapse/expand بدون پرش layout
- page/content transition کوتاه و جهت‌دار، بدون reset کردن scroll/state
- queue insert/remove/reorder feedback
- download/progress transition پایدار
- play/pause و state icon morph یا crossfade سبک
- artwork loading crossfade بدون flash
- context menu، tooltip، popover و dialog enter/exit
- toast/undo lifecycle
- equalizer/spectrum visualization فقط در صورت performance مناسب
- Now Playing expansion، lyrics highlighting و chapter change با حرکت کنترل‌شده
- skeleton loading به‌جای spinnerهای بی‌پایان، جایی که مناسب است

## قوانین performance و accessibility

- animation نباید core task، network، database یا playback thread را block کند.
- layout-heavy animation روی listهای بزرگ را محدود کن؛ transform/opacity مناسب را ترجیح بده.
- frame pacing را روی سخت‌افزار متوسط اندازه بگیر.
- `Reduce motion` یا setting معادل Windows را رعایت کن و fallback کم‌حرکت بساز.
- animation هرگز تنها راه انتقال meaning نباشد.
- در background/minimized حالت animation و polling غیرضروری را suspend کن.

---

# قابلیت‌ها و سیستم‌های نسل جدید

فهرست زیر فقط wishlist تزئینی نیست. Agent باید آن را با source، Core و parity matrix تطبیق دهد، dependencyها را مشخص کند و موارد لازم برای release را واقعاً پیاده‌سازی و تست کند. قابلیت‌های ادامه‌ی قبلی حداقل baseline هستند؛ نسخه‌ی جدید باید integration و UX آن‌ها را ارتقا دهد.

## A. Navigation و productivity

- back/forward history واقعی با restoration صفحه، scroll، filter و selection
- keyboard-first navigation و shortcut registry
- shortcut sheet قابل‌جست‌وجو
- command palette برای navigation و actionهای امن
- deep-link داخلی برای entityها و settings
- drag/drop فایل و folder، playlist، queue و Library در جاهای معتبر
- context menuهای state-aware بر اساس ownership، online/offline و media type
- undo برای mutationهایی که core امکان rollback امن دارد
- notification/toast center کنترل‌شده و بدون spam

## B. Home و discovery

- Home شخصی‌سازی‌شده با shelfهای core واقعی
- continue listening، recently played، downloaded/offline، local و spoken-word sections
- skeleton/empty/offline/error/retry state کامل
- refresh و event-driven update بدون reload کامل صفحه
- توضیح recommendation یا source جایی که داده‌ی core اجازه می‌دهد
- pin/hide/reorder shelf فقط اگر persistence تمیز و قابل‌فهم فراهم می‌شود
- Moods & Genres، charts، new releases، made for you و radio/mix surfaces با continuation واقعی

## C. Search نسل جدید

- typeahead سریع با debounce، history، completion و mixed preview
- keyboard selection، recent searches، clear history و accepted-query guards
- filterهای Songs/Artists/Albums/Playlists/Podcasts/Audiobooks/Local
- correction/fallback/lyrics matching با deduplication
- continuation و infinite loading کنترل‌شده
- offline/local search fallback
- highlight متن match شده بدون به‌هم زدن accessibility
- search state restoration هنگام back navigation

## D. Library حرفه‌ای

- Playlists/Artists/Albums/Podcasts/Audiobooks/Local/Downloads views
- sortهای Recents، A–Z، Z–A و هر sort واقعی پشتیبانی‌شده توسط core
- nested folders با breadcrumb، all/root/exact view
- create/rename/safe-delete و move-to-folder/root
- drag/drop و multi-select در صورت امکان امن
- compact/list/grid density controls
- pinned/favorite یا custom ordering فقط با persistence واقعی
- context actions کامل و state-aware
- large-library virtualization یا lazy rendering؛ scroll باید روان بماند

## E. Playlist و queue

- create account/local playlist با description و folder placement
- edit title/description، delete confirmation و ownership checks
- add-to-playlist picker حرفه‌ای با search، recent destinations و create-new
- remove/reorder tracks با drag و keyboard alternative
- sorting و restore-original-order در صورت پشتیبانی
- privacy/collaboration controls فقط از API واقعی
- queue groups، now/next، autoplay، previous context و source identity
- queue add/remove/reorder/clear با undo یا confirmation مناسب
- save queue as playlist در صورت امکان core
- recent queue و enhanced/smart recommendations فقط با مدل واقعی، نه fake

## F. Playback و Now Playing

- transport کامل، seek، volume، mute، shuffle، repeat، autoplay و rating
- gapless/crossfade/normalization مطابق قابلیت واقعی player
- quality و stream error recovery
- now-playing artwork، metadata، source و context navigation
- rich queue، lyrics، chapters، credits و devices panel
- mini player native با lifecycle درست، در صورت قرار گرفتن در release gate
- theater/fullscreen mode برای video فقط اگر playback video واقعاً پشتیبانی شده است
- sleep timer با fade و end-of-track/episode
- six-band equalizer، preset، enable/bypass و graph performant
- audio-device hot-plug، system-default و clear failure UX
- SMTC/media keys و taskbar state همگام
- crash/restart queue restoration بدون شروع ناخواسته‌ی playback

## G. Lyrics

- synced و plain lyrics
- auto-scroll با امکان pause-on-user-scroll و resume indicator
- translation/romanization و attribution
- click-to-seek
- provider/loading/not-found/error state
- full lyrics takeover
- font size/density و high-contrast
- edit/provider selection فقط اگر API واقعی و policy مناسب وجود دارد

## H. Podcasts و audiobooks

- browse، categories، search، follow/save و show/book pages
- episode/chapter progress، resume و played/unplayed
- speed 0.75× تا 3× با stepهای منطقی
- skip intervals قابل‌تنظیم
- full show notes با لینک و timestamp امن
- Podcasting 2.0، ID3، YouTube، description و SponsorBlock chapters
- chapter artwork، source و external link validation
- downloads، auto-download policy و listened cleanup در صورت support
- OPML import/export
- per-show settings فقط با persistence روشن

## I. Downloads و offline

- durable collection/track state: queued/downloading/downloaded/failed
- live progress، speed/ETA در صورت داده‌ی معتبر
- retry individual/all، pause/resume در صورت پشتیبانی واقعی
- remove membership با shared-file refcount semantics
- Offline Mode واقعی و واضح
- quality، location migration، storage usage، metered permission
- listened-track auto-cache و limit
- disk-full، permission، missing-file، stale-index و interrupted-migration recovery
- background task throttling و shutdown-safe persistence
- فیلتر و diagnostics فشرده بدون افشای secret

## J. Local music

- Windows folder picker و watched folders
- incremental scan، refresh و removal
- metadata، artwork و error diagnostics
- duplicate/moved-file handling تا حد پشتیبانی
- local playback و integration در Library/Search/Queue
- file-missing recovery و open-folder action امن
- network/removable drive behavior روشن

## K. Account و امنیت

- account snapshot و auth-event refresh
- secure new-account WebView2 sign-in
- multi-channel required selection
- identity switching با opaque selector
- saved Google account switch/remove
- add another account
- guarded sign-out/cancel/removal
- account-specific refresh و UI state
- stale cookie re-minting از profile ایزوله در صورت implementation کامل
- هیچ password/cookie/delegated ID در UI یا log

## L. Stats و history

- date-grouped account history و local history strategy روشن
- listening time، plays، songs، artists، episodes و streaks
- top songs/artists/albums با navigation/playback
- period controls
- charts روز/ساعت، calendar/heatmap و comparison فقط از داده‌ی واقعی
- guarded clear history و توضیح دقیق scope
- performant aggregation و cache invalidation

## M. Settings و system integration

- sectionهای دسته‌بندی‌شده و search داخل Settings
- playback، quality، normalize، crossfade، video/history
- podcast settings و write-only Podcast Index credentials
- local files، downloads، devices، equalizer، account و proxy
- close-to-tray، startup behavior و notification settings
- import/export settings فقط با schema/versioning امن
- About با version، build hash، licenses، data/log location و update status
- update checker/download فقط اگر signing و rollback طراحی شده باشد؛ auto-update نیمه‌کاره نساز

---

# Performance، reliability و معماری داخلی

نسخه‌ی جدید فقط نباید زیباتر باشد؛ باید زیر بار واقعی بهتر رفتار کند.

- UI thread را از network، database، image decode، file scan، download و core boot جدا نگه دار.
- request generation/cancellation برای search، entity و artwork داشته باش تا پاسخ دیررس state جدید را overwrite نکند.
- artwork cache باید disk-backed، bounded، deduplicated و failure-aware باشد.
- list/gridهای بزرگ را lazy/virtualized کن یا دست‌کم component churn را محدود کن.
- event burstها را coalesce کن؛ polling بی‌دلیل ممنوع است.
- core boot، auth، downloads و playback lifecycle باید shutdown-safe باشند.
- database migration باید versioned، atomic و backup-aware باشد.
- crash-safe settings write و corrupt-file recovery داشته باش.
- logها structured، bounded و redact شده باشند؛ support bundle نباید secret داشته باشد.
- startup time، first meaningful paint، navigation latency، search latency، memory، CPU idle و scroll frame pacing را اندازه بگیر و در گزارش ثبت کن.
- memory leak یا unbounded model/cache قابل‌قبول نیست.
- renderer fallback و GPU/driver failure را بررسی کن؛ software check جای real renderer acceptance را نمی‌گیرد.

هدف‌های اولیه برای اندازه‌گیری تعریف کن و سپس با سخت‌افزار واقعی tune کن؛ اعداد ساختگی را pass criterion قرار نده. regressionهای performance را با evidence مقایسه کن.

---

# فرآیند طراحی حرفه‌ای

1. ابتدا screenshot inventory از نسخه‌ی اولیه و هر continuation موجود بساز.
2. اطلاعات و workflowها را استخراج کن؛ صرفاً pixel copy نکن.
3. برای shell، Home، Search، Library، entity، Now Playing، Account، Downloads و Settings یک visual direction واحد تعریف کن.
4. design tokens و component states را قبل از تکثیر UI تثبیت کن.
5. اگر فایل Figma همراه ورودی است، آن را inspect کن و mismatchهای source/Figma را ثبت کن. Figma به‌تنهایی منبع رفتار نیست.
6. اگر Figma وجود ندارد، reference boards یا mockهای محدود بساز، ولی کار را در mock متوقف نکن؛ implementation native و runtime behavior خروجی اصلی است.
7. screenshot regression در اندازه‌ها و DPIهای اصلی تهیه کن.
8. هر redesign باید feature discoverability، keyboard flow و error recovery را بهتر کند؛ زیبایی که workflow را پنهان کند رد است.
9. visual debt، placeholder icon، temporary copy و incomplete animation را قبل از release sweep کن.

---

# خط مبنا و منبع حقیقت

- **نسخه‌ی اولیه/ریکاورشده (معادل خط مبنای alpha.8)** منبع حقیقت رفتارهای اصلی، APIها، مدل‌ها، playback، هویت و workflowهای اثبات‌شده است. ظاهر آن مرجع هویت و information architecture است، نه سقف کیفیت؛ نسخه‌ی جدید باید design system، iconography، motion، responsiveness و polish را به‌طور محسوس ارتقا دهد.
- اگر در فایل‌های تحویلی پوشه یا artifact مربوط به **alpha.9** وجود داشت، آن را فقط مرجع تاریخی شکست‌خورده بدان. محصول/UI آن رد شده است و نباید بازسازی، بسته‌بندی یا مبنای طراحی شود.
- ابتدا کل repository را inventory کن و این منابع را پیدا کن:
  - UI ریکاورشده، مخصوصاً routeها، shell، componentها و styleها
  - crateهای Rust مربوط به core، innertube و player
  - account/login/session state
  - download store، library folders، playlists، podcasts، audiobooks و stats
  - کدهای قدیمی Windows lifecycle، proxy، SMTC و tray
- هرجا source و توضیح متنی اختلاف داشتند، source ریکاورشده و رفتار runtime نسخه‌ی اولیه اولویت دارند؛ اختلاف را مستند کن.

اگر tree ادامه‌ی قبلی نیز همراه پروژه موجود است، این مسیرها/نام‌ها را پیدا و حفظ کن:

- `src-native-faithful/` — پیاده‌سازی فعال native
- `docs/native-port/PARITY_MATRIX.md` — ماتریس parity
- `docs/native-port/SECURE_WINDOWS_SIGN_IN.md` — طراحی میزبان امن ورود Windows
- `src-native-faithful/PORT_STATUS.md`
- `src-native-faithful/README.md`

اگر این فایل‌ها در بسته‌ی ورودی نبودند، از روی همین پرامپت و source اولیه ساختار معادل ایجاد کن؛ چیزی را کورکورانه فرض نکن.

---

# محدودیت‌های معماری غیرقابل‌مذاکره

## UI

- UI اصلی باید **Rust + Slint native scene graph** باشد.
- استفاده از Tauri، Wry، WebView2، HTML، CSS یا JavaScript برای رندر UI اصلی ممنوع است.
- WebView2 فقط برای یک پنجره‌ی جدا، موقت و platform-owned جهت ورود Google/YouTube مجاز است؛ این استثنا نباید به application surface تبدیل شود.
- UI جعلی، dashboard عمومی، طراحی متفاوت از Ztunes، placeholderهای دائمی یا mock data ممنوع است.
- ظاهر باید DNA و information architecture UI ریکاورشده را حفظ کند—shell، panelها، top bar، player bar، red identity و content hierarchy—اما spacing، typography، component quality، iconography، motion، responsive behavior و accessibility باید به سطح نسل جدید ارتقا پیدا کنند. pixel copy ضعیف یا redesign بی‌هویت هر دو مردودند.

## Core و playback

- `encore-core`، `innertube` و `player` را حفظ و reuse کن.
- backend جایگزین، API mock، queue جعلی یا player نمایشی نساز.
- قراردادهای اصلی `SongItem`، `PlayContext`، queue continuation، source identity و auth state را حفظ کن.
- desktop V8/BotGuard و QuickJS cipher موردنیاز source را حذف یا با راه‌حل ضعیف جایگزین نکن.
- playback باید به libmpv و state واقعی متصل باشد.

## Network

- routing عادی Windows را حفظ کن تا TUN/VPNهای خارجی مانند Hiddify، V2Ray یا Windscribe کار کنند.
- VPN داخلی نساز.
- proxy automatic/PAC را جدا از direct/manual mode پیاده‌سازی کن.
- credentialهای Google را از relay اختصاصی عبور نده.

## امنیت حساب

- password field، cookie textbox، paste-cookie flow در UI، JavaScript cookie bridge و نمایش session material ممنوع است.
- کوکی‌ها، `SAPISID`، `SID`، `__Secure-*`، delegated channel IDs و visitor data هرگز نباید وارد Slint، log، clipboard، command line، telemetry یا error message شوند.
- Slint فقط display metadata و opaque selector دریافت می‌کند.
- account switching/removal باید از APIهای ریکاورشده استفاده کند.
- sign-in جدید باید با پنجره‌ی ایزوله‌ی Win32/WebView2 و cookie manager بومی انجام شود و مستقیم به `encore_core::login::capture` / `AppState::sign_in` متصل شود.

---

# وضعیت پیاده‌سازی قبلی که باید ابتدا راستی‌آزمایی شود

اگر `src-native-faithful` در ورودی وجود دارد، این قابلیت‌ها قبلاً در source پیاده‌سازی شده‌اند؛ اما هیچ ادعایی را بدون inspect و test نپذیر. اگر فقط نسخه‌ی اولیه همراه پرامپت است و continuation native موجود نیست، فهرست زیر همچنان **حداقل feature baseline اجباری نسخه‌ی جدید** است و باید از روی Core و source مرجع بازسازی و سپس ارتقا داده شود؛ این موارد optional نیستند:

- shell native سه‌پنله، top bar، player bar و navigation
- Home، Library، Search/Browse و entityها با core واقعی
- playback، queue، seek، volume، shuffle، repeat، rating و Autoplay
- lyrics، local files، downloads، audio devices، equalizer و sleep timer
- podcast/audiobook flows، speed، progress، chapters و episode details
- playlist create/edit/delete/reorder و nested Library folders
- listening history و stats
- Windows frame persistence، PMv2 DPI، tray، SMTC و single-instance foundation
- account snapshot، cached artwork، auth refresh
- display-only YouTube identities و saved Google accounts
- opaque-selector identity switching
- saved-account switching/removal
- required identity selection برای multi-channel session
- confirmation gates برای remove و sign-out/cancel

نتایج گزارش‌شده‌ی قبلی که باید از logها بررسی شوند:

- focused Slint surface check: موفق، حدود 27 ثانیه
- focused backend check: موفق، حدود 2 دقیقه و 16 ثانیه
- software source-integration check: موفق، حدود 28.40 ثانیه
- full default-Skia integrated `cargo check`: موفق، حدود 3 دقیقه و 36 ثانیه
- download-store harness: 10 تست موفق

این نتایج فقط source integration را ثابت می‌کنند، نه اجرای واقعی Windows. لاگ‌ها را بررسی کن، سپس checkهای لازم را دوباره روی commit نهایی اجرا کن.

محدودیت شناخته‌شده‌ی host قبلی: حدود 1.9 GiB RAM و بدون swap. در چنین hostی از این تنظیم‌ها استفاده کن:

- `CARGO_INCREMENTAL=0`
- `CARGO_BUILD_JOBS=1`
- generated Slint bindings را در crate جدا نگه دار
- package-local debug info را برای crateهای بسیار بزرگ در dev checks کاهش بده
- buildهای همزمان یا debug buildهای unconstrained را اجرا نکن
- targetهای عظیم قدیمی را فقط پس از ثبت لاگ و با احتیاط پاک کن

اما release artifact نهایی را ترجیحاً روی Windows x64 واقعی یا CI با RAM کافی بساز.

---

# روش کار اجباری

## فاز صفر — حفاظت و inventory

1. از ورودی اصلی backup یا immutable copy بساز.
2. repository status، فایل‌ها، toolchain، lockfile و architecture را ثبت کن.
3. اگر Git وجود ندارد، یک repository محلی ایجاد کن و baseline commit بزن؛ فایل‌های secret یا cache را commit نکن.
4. artifactهای alpha.9 را از خط محصول جدا کن، اما تا وقتی ارزش مرجع دارند بدون دلیل حذف نکن.
5. parity matrix بساز یا نسخه‌ی موجود را line-by-line audit کن.
6. هیچ قابلیت موجود و سالمی را برای سریع‌تر شدن build حذف نکن.

## فاز یک — build قابل‌بازتولید

1. نسخه‌ی Rust/Cargo را pin کن.
2. build prerequisites Windows را مستند و خودکار کن.
3. host checks، Windows target checks و release build را به scriptهای جدا تقسیم کن.
4. warningها و errorها را حل کن؛ با `allow` سراسری پنهان نکن.
5. هر تغییر را با کوچک‌ترین harness ممکن validate کن، سپس integration کامل را اجرا کن.

## فاز دو — بستن blockerهای محصول

به ترتیب اولویت:

1. Secure native WebView2 sign-in host
2. real-Windows boot و main window lifecycle
3. playback/mpv/audio device acceptance
4. account switching/removal/channel-picker runtime
5. Library folders و playlist workflows runtime
6. downloads و offline behavior
7. tray، close-to-tray، SMTC/media keys و single-instance
8. DPI/multi-monitor/frame persistence
9. proxy/PAC/direct mode و external TUN/VPN routing
10. UI parity و accessibility/keyboard polish

برای هر مورد:

- source reference را مشخص کن
- acceptance criteria بنویس
- implementation را انجام بده
- focused test اجرا کن
- integration test اجرا کن
- evidence و log نگه دار
- parity matrix را فقط بعد از pass به‌روزرسانی کن

---

# الزامات دقیق Secure Sign-in

طراحی موجود در `docs/native-port/SECURE_WINDOWS_SIGN_IN.md` را در صورت وجود اجرا کن. حداقل الزامات:

- Win32 child/owned auth window حدود 480×680 logical px
- WebView2 با profile جدا و persistent زیر `%LOCALAPPDATA%/Ztunes/WebView2/Account`
- default Edge UA؛ UA متناقض spoof نکن
- COM/WebView2 فقط روی STA/UI thread
- cookie extraction با `ICoreWebView2CookieManager` شامل HttpOnly cookies
- strict allowlist برای `google.com` و `youtube.com` و subdomain واقعی
- ساخت header فقط در Rust و فقط از cookieهای YouTube
- deterministic duplicate resolution با اولویت domain خاص‌تر
- polling هر یک ثانیه و nudge روی navigation/load
- ServiceLogin و AddSession با YouTube hand-off ریکاورشده
- timeout/convergence/retryهای `crates/core/src/login.rs` را تغییر نده
- Add account فقط cookieهای Google/YouTube همان profile ایزوله را پاک کند؛ SQLite accounts را دست نزند
- close/cancel باید `read_jar -> None` بدهد
- session generation برای رد callbackهای دیررس
- devtools، default context menus، downloads، popup escape و navigation غیرمجاز را ببند
- focus را بعد از پایان به Slint window برگردان
- WebView2 Runtime missing را تمیز و قابل‌فهم گزارش کن

Host-independent test برای URL، hostname، domain filtering، duplicate resolution، cancellation و stale generation بنویس. سپس focused MSVC check و real-Windows sign-in با disposable test account انجام بده.

---

# parity موردنیاز محصول

قبل از اعلام نسخه‌ی نهایی، حداقل این حوزه‌ها باید usable و متصل به core واقعی باشند:

## Shell و Windows

- top bar، navigation، back/forward
- سه panel و resize/collapse behavior
- player bar کامل
- frame restore، maximize/minimize/close
- multi-monitor و 100/125/150/200% DPI
- tray و close-to-tray
- SMTC/media keys
- single-instance wake/foreground
- miniplayer اگر در نسخه‌ی مرجع جزو workflow اصلی است

## محتوا

- Home و smart shelves
- Library و filters/sorting/folders
- Search suggestions، categories، filters، corrections و continuationها
- album، artist، playlist، liked songs، mixes و radio
- podcasts، episodes، shows، chapters و progress
- audiobooks، books، chapters و resume
- local files
- history و stats

## Playback

- play/pause/next/previous
- seek/volume
- shuffle/repeat/autoplay
- queue play/remove/reorder/clear/previous context
- ratings
- lyrics synced/plain و click-to-seek
- spoken-word speed
- sleep timer
- equalizer
- audio-device switching
- playback/error recovery واقعی

## Library/workflows

- playlist create/edit/delete
- add/remove/reorder tracks
- folders create/rename/safe-delete/move
- account/local playlist behavior
- download collections/tracks، retry/remove/offline
- save/follow/played actions
- confirmations و error states

## Settings/account

- playback/video/history settings
- podcast settings و OPML
- write-only Podcast Index credentials
- proxy modes
- account snapshot
- secure new sign-in
- identity selection/switch
- saved-account switch/remove
- sign-out/cancel

برای قابلیت‌هایی که واقعاً برای نسخه‌ی مرجع ضروری‌اند ولی هنوز کامل نشده‌اند، یا تکمیلشان کن یا صریحاً release gate را fail اعلام کن؛ آن‌ها را پنهان نکن.

---

# استاندارد UI/UX

توکن‌های اصلی ریکاورشده را حفظ کن:

- background: `#050506`
- base panel: `#0b0b0d`
- highlighted panel: `#151518`
- menu: `#1a1a1e`
- signal red: `#ff1838`
- hover red: `#ff3550`
- pressed red: `#db0d2a`
- accent text: `#ff5167`
- primary text: white
- subdued text: `#b3b3b3`
- shell: top bar 64px، outer gaps 8px، player 72px

از brand assetهای واقعی Ztunes استفاده کن، نه iconهای illustrative قدیمی. در نبود font قابل‌توزیع، fallback native نزدیک و قانونی انتخاب کن. keyboard focus، screen reader labels، contrast، disabled/loading/error/empty state و reduced-motion را بررسی کن.

هر تغییر بصری عمده باید با screenshot مقایسه‌ای در DPIهای اصلی بررسی شود. زیباسازی مجاز است فقط وقتی هویت و workflow مرجع را خراب نکند.

---

# تست و تعریف Done

## هیچ featureی Done نیست مگر اینکه:

1. code path واقعی داشته باشد
2. mock/demo نباشد
3. focused check/test پاس شود
4. integration check پاس شود
5. در UI قابل‌دسترسی باشد
6. error/cancel/empty/loading state داشته باشد
7. secrets را leak نکند
8. parity matrix و status بعد از pass به‌روز شوند

## هیچ Releaseی Done نیست مگر اینکه:

- design-system sweep، icon sweep، copy sweep، animation sweep و accessibility sweep تکمیل شوند
- هیچ placeholder icon، emoji/glyph موقت، dead button، mock row، صفحه‌ی نیمه‌کاره یا animation شکسته باقی نماند
- visual regression در compact/standard/wide و DPIهای اصلی بازبینی شود
- startup، idle CPU، memory، search latency، scroll و artwork loading اندازه‌گیری و regressionهای مهم رفع شوند
- `cargo check` و تست‌های انتخابی بدون warning غیرقابل‌توضیح پاس شوند
- Release EXE با target `x86_64-pc-windows-msvc` ساخته شود
- EXE روی Windows تمیز launch شود
- playback واقعی حداقل روی چند track تست شود
- login، account switch، channel selection و sign-out تست شوند
- Library folders و playlist editing تست شوند
- tray، SMTC، media keys و single-instance تست شوند
- DPI و multi-monitor smoke test شوند
- installer نصب، repair/upgrade و uninstall شود
- executable و installer hash شوند
- secret scan روی source، logs و artifact staging انجام شود
- هیچ cookie/password/token در log نباشد
- known issues صادقانه ثبت شوند

---

# Packaging

پس از عبور از Windows gate:

1. Release build را در محیط تمیز بساز.
2. runtimeهای لازم مثل mpv و هر DLL ضروری را فقط با مجوز صحیح stage کن.
3. installer مدرن x64 بساز؛ WiX Toolset یا NSIS/Inno Setup قابل‌قبول است، ولی انتخاب را مستند کن.
4. موارد زیر را پیاده‌سازی کن:
   - per-user یا per-machine install آگاهانه
   - Start Menu shortcut
   - Desktop shortcut اختیاری
   - Add/Remove Programs metadata
   - upgrade code/product version صحیح
   - uninstall تمیز بدون حذف library/account data مگر با انتخاب صریح کاربر
   - حفظ `%LOCALAPPDATA%/Ztunes` در upgrade
   - جلوگیری از اجرای همزمان نسخه‌ی قدیمی هنگام upgrade
5. signing pipeline را آماده کن. اگر certificate موجود نیست، artifact را صادقانه unsigned بنام و روش امضا را مستند کن.
6. SHA-256 تولید کن.

نام پیشنهادی artifactها:

- `Ztunes-<version>-windows-x64.exe`
- `Ztunes-Setup-<version>-windows-x64.exe`
- `SHA256SUMS.txt`
- `BUILD-AND-TEST-REPORT.md`

---

# رفتار با محدودیت‌ها و خطاها

- اگر host کمبود RAM دارد، build را بی‌هدف تکرار نکن. processها را بررسی کن، stale compiler را ببند، check را split کن و از artifactهای گرم استفاده کن.
- timeout را success حساب نکن.
- SIGKILL/OOM را failure ثبت کن، نه test pass.
- اگر تست به credential یا Windows واقعی نیاز دارد، harness را آماده کن و آن را روی Windows واقعی اجرا کن؛ با host check جایگزینش نکن.
- اگر dependency یا SDK کم است، bootstrap script بساز و نسخه را pin کن.
- برای سریع شدن، امنیت، core fidelity، runtime validation یا uninstall correctness را حذف نکن.
- هیچ secret واقعی را commit نکن.
- از source drift غیرمرتبط دوری کن؛ تغییرات را کوچک، قابل‌بررسی و مرحله‌ای نگه دار.

---

# گزارش‌دهی اجباری

در طول کار یک فایل status زنده نگه دار و پس از هر milestone این موارد را ثبت کن:

- چه چیزی تغییر کرد
- source reference
- فایل‌های تغییرکرده
- command دقیق تست
- نتیجه و زمان
- log path
- known limitations
- next blocker

در پایان یک جدول ارائه بده:

| Gate | Result | Evidence |
|---|---|---|
| Host compile | PASS/FAIL | log |
| Windows MSVC compile | PASS/FAIL | log |
| Unit/focused tests | PASS/FAIL | log |
| Design system/component states | PASS/FAIL | review + screenshots |
| Professional icon set/DPI sharpness/licensing | PASS/FAIL | asset audit |
| Motion/reduced-motion/frame pacing | PASS/FAIL | Windows capture + metrics |
| Visual regression at compact/standard/wide + DPI matrix | PASS/FAIL | screenshot report |
| Startup/memory/scroll/search performance | PASS/FAIL | benchmark report |
| Real Windows boot | PASS/FAIL | report |
| Playback | PASS/FAIL | report |
| Secure sign-in | PASS/FAIL | report |
| Account switching | PASS/FAIL | report |
| Library/playlists | PASS/FAIL | report |
| Tray/SMTC/single-instance | PASS/FAIL | report |
| DPI/multi-monitor | PASS/FAIL | report |
| Installer install/upgrade/uninstall | PASS/FAIL | report |
| Secret scan | PASS/FAIL | report |

اگر هر gate حیاتی FAIL است، release را نهایی اعلام نکن.

---

# دستور شروع فوری

اکنون کار را این‌گونه آغاز کن:

1. فایل‌های تحویلی را inventory کن و baseline واقعی را مشخص کن.
2. `PARITY_MATRIX.md` و status موجود را با source تطبیق بده.
3. buildهای focused و integrated موجود را بازتولید کن.
4. secure Windows WebView2 sign-in را به‌عنوان blocker اول تکمیل کن.
5. سپس روی Windows واقعی boot/playback/account/Library/tray/SMTC/DPI را اجرا و اصلاح کن.
6. بعد Release EXE و installer را بساز و install/upgrade/uninstall را تست کن.
7. فقط artifactهای تست‌شده را تحویل بده.

در پاسخ اول، صرفاً برنامه‌ریزی طولانی ارائه نکن. بلافاصله inventory و commandهای اولیه را اجرا کن، سپس یک گزارش کوتاه شامل baseline، blocker اول و اولین نتیجه‌ی قابل‌اثبات بده. تا وقتی gateها پاس نشده‌اند متوقف نشو و محصول ناقص را نهایی معرفی نکن.
