# Privacy Policy / Gizlilik ve Kişisel Verilerin Korunması Politikası

*Last updated / Son güncelleme: 2026-12-19*

## English

This Privacy Policy explains how **YT Wave Music** (developed by **Mert Karasu**) handles data.

1. **Google / YouTube Music Session (Local Only)**:
   - When you sign in to `https://music.youtube.com`, your session cookies and browser storage remain **solely on your own computer** inside `%LOCALAPPDATA%\ytm-desktop\webview`.
   - YT Wave Music never reads, copies, transmits, or stores your Google password, email, or account credentials on any external server.
2. **Local Preferences**:
   - Theme, language, hotkey bindings, and window preferences are stored locally in browser `localStorage` and are never uploaded.
3. **Optional Pro License Verification (`YT Wave Pro`)**:
   - If you activate a Pro license key, only the **license key** (`YTW-...`) and a **randomly generated local device ID** (`dev-...`) are sent to our Supabase backend solely to verify activation and enforce device limits.
   - No hardware serial numbers, IP logs, email addresses, or personal identities are stored in the license table.
4. **Optional Friends Activity Feature (`opt-in`)**:
   - Only when you are a Pro user **and** choose to create a `@nick` with activity sharing enabled, the following minimal data is stored in Supabase (EU region — `eu-central-1`):
     - Your chosen `@nick`
     - Online/offline status & last heartbeat timestamp
     - Currently playing song title, artist, album artwork URL (public YouTube Music URL), and play/pause state (only while sharing is ON)
   - You can turn off **"Share what I'm listening to"** at any time inside the Friends panel.
5. **Bluetooth Battery Reader & Audio Switcher (Local Only)**:
   - Bluetooth headset battery readings and Windows audio output device lists are processed **100% locally** in memory and are **never** sent over the internet.
6. **Discord Rich Presence (Optional, Local IPC)**:
   - When toggled ON, track metadata is sent directly to your local Discord desktop client via Windows named pipe (`\\.\pipe\discord-ipc-0`).
7. **No Analytics, No Ads, No Third-Party Tracking**:
   - YT Wave Music contains **no** telemetry, **no** crash reporters, **no** analytics SDKs, and **no** advertising trackers.
8. **Data Deletion Requests**:
   - To request deletion of your `@nick` or friendship data from Supabase, contact the author (**Mert Karasu**) via GitHub Issues on `https://github.com/northywonder/yt-wave-music`.

---

## Türkçe (6698 sayılı KVKK Bilgilendirmesi)

Bu metin, **Mert Karasu** tarafından geliştirilen **YT Wave Music** masaüstü uygulamasının veri işleme ilkelerini açıklar.

1. **Google / YouTube Music Oturumu (Yalnızca Yerel)**:
   - `https://music.youtube.com` hesabınıza giriş yaptığınızda oturum çerezleriniz ve tarayıcı verileriniz **yalnızca kendi bilgisayarınızda** (`%LOCALAPPDATA%\ytm-desktop\webview`) tutulur.
   - Geliştirici Google şifrenizi, e-posta adresinizi veya oturum bilgilerinizi görmez, saklamaz ve hiçbir sunucuya aktarmaz.
2. **Yerel Ayarlar**:
   - Tema, dil, kısayol tuşları ve pencere tercihleri yalnızca cihazınızda saklanır.
3. **İsteğe Bağlı Pro Lisans Doğrulaması (`YT Wave Pro`)**:
   - Pro lisans anahtarı girildiğinde, yalnızca **lisans anahtarı** (`YTW-...`) ve uygulama tarafından rastgele üretilen **yerel cihaz kimliği** (`dev-...`) aktivasyon kontrolü amacıyla Supabase sunucusuna gönderilir.
   - Lisans tablosunda ad-soyad, e-posta, donanım seri numarası veya kimlik bilgisi tutulmaz.
4. **İsteğe Bağlı Friends Aktivitesi (`opt-in`)**:
   - Yalnızca Pro kullanıcısıysanız **ve** kendi isteğinizle `@nick` oluşturup paylaşımı açık bırakırsanız Supabase (`eu-central-1`) üzerinde şu sınırlı veriler tutulur:
     - Seçtiğiniz `@nick`
     - Çevrimiçi/çevrimdışı durumu ve son bağlantı zamanı
     - Paylaşım açıkken çalan şarkı adı, sanatçı, herkese açık albüm kapağı bağlantısı ve oynat/duraklat durumu
   - **"Dinlediğimi arkadaşlarla paylaş"** seçeneğini istediğiniz an kapatabilirsiniz.
5. **Bluetooth Şarj Okuyucu ve Ses Çıkış Değiştirici (Yalnızca Yerel)**:
   - Kulaklık şarj bilgileri ve ses çıkış cihazları **%100 yerel** olarak cihazınızda işlenir, internete gönderilmez.
6. **Discord Rich Presence (İsteğe Bağlı, Yerel IPC)**:
   - Açık olduğunda şarkı bilgisi yalnızca bilgisayarınızdaki Discord masaüstü uygulamasına yerel pipe (`\\.\pipe\discord-ipc-0`) üzerinden iletilir.
7. **Takip ve Reklam Yok**:
   - Uygulamada hiçbir analitik, reklam takipçisi veya telemetri kodu bulunmaz.
8. **Veri Silme Talebi**:
   - Supabase'deki `@nick` veya arkadaşlık verilerinizin silinmesini talep etmek için `https://github.com/northywonder/yt-wave-music` GitHub deposu üzerinden geliştirici (**Mert Karasu**) ile iletişime geçebilirsiniz.
