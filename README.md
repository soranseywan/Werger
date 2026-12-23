<p align="center">
  <img src="./src/assets/werger-logo.svg" width="92" height="92" alt="Werger Logo" />
</p>

<h1 align="center">Werger</h1>

<p align="center">
  <a href="#english">English</a> ·
  <a href="#کوردی-سۆرانی">کوردی (سۆرانی)</a> ·
  <a href="#kurdî-kurmancî">Kurdî (Kurmancî)</a> ·
  <a href="#فارسی">فارسی</a>
</p>

---

## Screenshots

<table>
  <tr>
    <th>Translate selected or typed text</th>
    <th>Search supported languages</th>
    <th>Customize language shortcuts</th>
  </tr>
  <tr>
    <td><a href="docs/screenshots/translation.jpg"><img src="docs/screenshots/translation.jpg" width="260" alt="Werger translating an English sentence into Persian" /></a></td>
    <td><a href="docs/screenshots/languages.jpg"><img src="docs/screenshots/languages.jpg" width="260" alt="Werger’s searchable language picker" /></a></td>
    <td><a href="docs/screenshots/shortcuts.jpg"><img src="docs/screenshots/shortcuts.jpg" width="260" alt="Quick settings with configurable shortcuts for English, Persian, Sorani, and Kurmanji" /></a></td>
  </tr>
</table>

## English

**Werger** is an ultra-lightweight, fast, smart dual-mode desktop translator built with **Rust** and **Tauri v2**, supporting **112+ languages** with first-class support for **English, Kurdish (Sorani & Kurmanji), and Persian**.

### Key Features
- **Smart Dual-Mode Hotkey** (`Alt+Shift+Q` by default, fully customizable):
  - **Read Mode:** Select text in any foreign language → instantly translates into your native/default language.
  - **Write & Replace Mode:** Write and select text in your native language → translates to your target language with optional **Replace Original Text** (`Ctrl+Enter` or silent auto-replace).
- **112+ Languages + Searchable Picker:** Paginated searchable picker with **zero scrollbars**.
- **Customizable Per-Language Quick Shortcuts:** Default `Alt+1` (`en`), `Alt+2` (`fa`), `Alt+3` (`ckb`), `Alt+4` (`ku`) — add any language, click any shortcut pill to record a new combo, or remove it.
- **3 Switchable Design Styles (inside Settings):** **Apple HIG** (restrained translucent glass approximation on Windows), **Microsoft Fluent 2**, and **Google Material 3**, with `System / Light / Dark` modes and **WCAG AA** contrast tuning.
- **Modular 4-Language UI (`src/locales/`):** Each UI language lives in its own isolated file (`en.js`, `ckb.js`, `ku.js`, `fa.js`) with live RTL/LTR switching and bundled offline fonts (**Inter** + **Vazirmatn**).
- **Multiple Translation Engines:**
  - **Google Free (Default):** No API key required, anti-429 multi-endpoint fallback chain.
  - **Optional AI Providers:** **Gemini** and **OpenAI-compatible** endpoints (Groq, OpenRouter, DeepSeek, Ollama) with tone control.
- **System Tray & Launch at Windows Startup:** Runs quietly via `HKCU\...\Run` (no admin rights required).
- **Fast & Memory-Light:** Built-in bounded translation cache (`256` entries), standalone ~4.9 MB Windows executable.

### Build & Test
```bash
# Run core Rust unit tests (no WebKit/GTK needed)
cargo test --manifest-path src-tauri/Cargo.toml --no-default-features

# Build Windows Release executable
npm install
npm run build
# or run build-windows.bat on Windows
```

### Add or Edit a UI Language
All interface strings live in separate files under `src/locales/`:
- `src/locales/index.js` — language registry
- `src/locales/en.js` — English
- `src/locales/ckb.js` — Kurdish (Sorani)
- `src/locales/ku.js` — Kurdish (Kurmanji)
- `src/locales/fa.js` — Persian

To add a language, create `src/locales/<code>.js`, add its `<script>` tag in `src/index.html`, and register it in `src/locales/index.js`.

### License — Werger Source-Available License v1.0
Copyright © 2026 **Soran Seywan** ([github.com/soranseywan](https://github.com/soranseywan)).

See [LICENSE](./LICENSE) for full terms.

---

## کوردی (سۆرانی)

**Werger (وەرگێڕ)** بەرنامەیەکی زۆر سووک، خێرا و زیرەکە بۆ وەرگێڕان لەسەر دێسکتۆپ، کە بە **Rust** و **Tauri v2** دروست کراوە و پشتگیری لە زیاتر لە **١١٢ زمان** دەکات بە گرنگیدانی تایبەت بە **ئینگلیزی، کوردی (سۆرانی و کورمانجی) و فارسی**.

### تایبەتمەندییە سەرەکییەکان
- **شۆرتکەتی زیرەکی دوودۆخی** (بنەڕەتی: `Alt+Shift+Q`، قابلی گۆڕین):
  - **دۆخی خوێندنەوە:** دەق بە زمانێکی تر هەڵبژێرە ← یەکسەر دەیکاتە سەر زمانی دایکت.
  - **دۆخی نووسین و جێگۆڕکێ:** دەق بە زمانی خۆت بنووسە و هەڵبژێرە ← وەردەگێڕێتە سەر زمانی مەبەست لەگەڵ توانای **جێگۆڕکێی دەق** (`Ctrl+Enter` یان خۆکار).
- **١١٢+ زمان + گەڕانی خێرا:** پەنجەرەی هەڵبژاردنی پەڕە-پەڕە **بێ هیچ سکڕۆڵێک**.
- **شۆرتکەتی تایبەتی زمانی مەبەست:** بنەڕەتی `Alt+1` (`en`)، `Alt+2` (`fa`)، `Alt+3` (`ckb`)، `Alt+4` (`ku`) — دەتوانیت زمانی نوێ زیاد بکەیت، شۆرتکەتەکان بگۆڕیت یان لایان ببەیت.
- **٣ ستایلی دیزاین لەناو ڕێکخستن:** **Apple HIG** (ڕووکاری نیمچەشوشەیی)، **Microsoft Fluent 2** و **Google Material 3** لەگەڵ دۆخی `System / Light / Dark` و کۆنتراستی ستاندارد.
- **فایلی زمانی جیاکراوە (`src/locales/`):** هەر زمانێکی ڕووکار لە فایلی سەربەخۆی خۆیدایە (`en.js`, `ckb.js`, `ku.js`, `fa.js`) لەگەڵ گۆڕینی خۆکاری RTL/LTR و فۆنتی **Inter** + **Vazirmatn**.
- **بزوێنەرەکانی وەرگێڕان:** **Google خۆڕایی** (بێ API Key و بە زنجیرەی دژە-429)، هەروەها پشتگیری ئارەزوومەندانە لە **Gemini** و **OpenAI / Groq / DeepSeek / Ollama**.
- **کارپێکردنی خۆکار لەگەڵ ویندۆز:** لە تەنیشت کاتژمێر (System Tray) بەبێ پێویستی بە Admin.

### مۆڵەتنامە (لایسنس)
مافی لەبەرگرتنەوە © 2026 **Soran Seywan** ([github.com/soranseywan](https://github.com/soranseywan)).
---

## Kurdî (Kurmancî)

**Werger** bernameyeke wergerê ya pir sivik, bilez û jîr a ji bo sermaseyê ye, ku bi **Rust** û **Tauri v2** hatiye çêkirin û piştgirî dide **+112 zimanan**, bi taybetî **Îngilîzî, Kurdî (Soranî û Kurmancî) û Farisî**.

### Taybetmendiyên Sereke
- **Kurterêya jîr a du-mod** (bingehîn: `Alt+Shift+Q`, dikare were guhertin):
  - **Moda Xwendinê:** Nivîsa bi zimanekî din hilbijêre → yekser werdigerîne ser zimanê te yê dayikê.
  - **Moda Nivîsandin û Guhertinê:** Bi zimanê xwe binivîse û hilbijêre → werdigerîne zimanê armancê bi vebijarka **guhertina nivîsa resen** (`Ctrl+Enter` an xweber).
- **+112 ziman + lêgerîna bilez:** Hilbijêra rûpelkirî **bê scrollbar**.
- **Kurterêyên taybet ji bo zimanê armancê:** Bingehîn `Alt+1` (`en`), `Alt+2` (`fa`), `Alt+3` (`ckb`), `Alt+4` (`ku`) — tu dikarî zimanên din zêde bikî, kurterêyan biguherînî an jî rakî.
- **3 şêwazên dîzaynê di Mîhengan de:** **Apple HIG**, **Microsoft Fluent 2** û **Google Material 3**, ligel modên `System / Light / Dark` û kontrasteke zelal.
- **Pelên ziman ên cuda (`src/locales/`):** Her zimanê rûkarê di pela xwe ya serbixwe de ye (`en.js`, `ckb.js`, `ku.js`, `fa.js`) bi guherîna xweber a RTL/LTR û fontên **Inter** + **Vazirmatn**.
- **Motorên wergerê:** **Google belaş** (bê API Key û bi zincîra dijî-429), ligel piştgiriya vebijarkî ji bo **Gemini** û **OpenAI / Groq / DeepSeek / Ollama**.
- **Vebûna xweber bi Windowsê re:** Di System Tray de bê destûra Admin dixebite.

### Lîsans
Mafê kopîkirinê © 2026 **Soran Seywan** ([github.com/soranseywan](https://github.com/soranseywan)).

---

## فارسی

**Werger (وەرگێڕ)** یک مترجم دسکتاپ فوق‌سبک، سریع و هوشمند است که با **Rust** و **Tauri v2** ساخته شده و از بیش از **۱۱۲ زبان** با تمرکز ویژه بر **انگلیسی، کوردی (سورانی و کورمانجی) و فارسی** پشتیبانی می‌کند.

### ویژگی‌های کلیدی
- **شورتکات هوشمند دومرحله‌ای** (پیش‌فرض: `Alt+Shift+Q`، قابل تنظیم):
  - **حالت خواندن:** متن به زبان دیگر را انتخاب کن ← بلافاصله به زبان مادری/پیش‌فرض ترجمه می‌شود.
  - **حالت نوشتن و جایگزینی:** متن را به زبان خودت بنویس و انتخاب کن ← به زبان مقصد ترجمه می‌شود با قابلیت **جایگزینی روی متن اصلی** (`Ctrl+Enter` یا خودکار).
- **بیش از ۱۱۲ زبان با جستجو:** پنجره‌ی صفحه‌بندی‌شده **بدون هیچ اسکرول‌باری**.
- **شورتکات اختصاصی زبان مقصد:** پیش‌فرض `Alt+1` (`en`)، `Alt+2` (`fa`)، `Alt+3` (`ckb`)، `Alt+4` (`ku`) — امکان افزودن هر زبان دلخواه، تغییر کلید ترکیبی و حذف.
- **۳ استایل طراحی داخل تنظیمات:** **Apple HIG** (با ظاهر نیمه‌شفاف الهام‌گرفته از شیشه)، **Microsoft Fluent 2** و **Google Material 3** با حالت‌های `System / Light / Dark` و کنتراست بهینه‌شده.
- **فایل‌های زبان مجزا (`src/locales/`):** هر زبان رابط کاربری در فایل مستقل خودش قرار دارد (`en.js`, `ckb.js`, `ku.js`, `fa.js`) با تغییر خودکار RTL/LTR و فونت‌های آفلاین **Inter** + **Vazirmatn**.
- **موتورهای ترجمه:** **Google رایگان** (بدون نیاز به API Key، با زنجیره‌ی جایگزین ضد-429)، به همراه پشتیبانی اختیاری از **Gemini** و **OpenAI / Groq / DeepSeek / Ollama**.
- **اجرای خودکار با شروع ویندوز:** فعال در System Tray بدون نیاز به دسترسی Admin.

### لایسنس (شرایط استفاده و انتشار)
کپی‌رایت © 2026 **Soran Seywan** ([github.com/soranseywan](https://github.com/soranseywan)).

### Windows updates

The first normal launch opens Settings. Werger checks the latest stable public GitHub Release by default. Users can check and install updates without a GitHub account.

To publish, run the **Publish signed Windows update** workflow from the desired source ref, with English release notes. Configure the `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` repository secrets to match the embedded Tauri public key. The workflow stages the installer, signature, and update manifest in a draft GitHub Release, then publishes it as latest. A release version must be new and match the version in the app manifests.

Locally, set the Tauri signing environment variables before running `npm run build`. If publishing manually, upload the installer and `.sig` to a draft release. Use `prepare-update.ps1 -BaseUrl <GitHub release download directory> -Notes <English notes>` to generate `latest.json`, upload it to the draft, then publish. The generated update uses public download links and does not depend on GitHub API credentials or quota. To use a separate HTTPS host, prepare the files with that host’s base URL and set the manifest URL in Settings → Updates.
