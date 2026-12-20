//! Which language the app speaks, and the few strings the backend shows itself (tray menu).
//! The window's strings live in app/src/lib/locales.

/// Same codes as `LANGUAGES` in app/src/lib/i18n.ts.
pub const SUPPORTED_LANGUAGES: &[&str] =
    &["en", "de", "es", "fr", "it", "pl", "pt-BR", "tr", "uk", "ru", "ja", "ko", "zh-CN"];

/// The language to use: the user's choice if it is supported, else the closest match for a
/// Windows locale like `pt-PT` or `zh-Hans-CN`, else English.
pub fn resolve(choice: Option<&str>, system_locale: &str) -> &'static str {
    if let Some(code) = choice.and_then(|c| SUPPORTED_LANGUAGES.iter().find(|s| s.eq_ignore_ascii_case(c))) {
        return code;
    }
    let primary = system_locale.split(['-', '_']).next().unwrap_or("").to_ascii_lowercase();
    match primary.as_str() {
        "pt" => "pt-BR",
        "zh" => "zh-CN",
        // Belarusian users usually read Russian better than English.
        "be" => "ru",
        p => SUPPORTED_LANGUAGES.iter().find(|s| **s == p).copied().unwrap_or("en"),
    }
}

pub struct TrayTexts {
    pub on: &'static str,
    pub off: &'static str,
    pub open: &'static str,
    pub quit: &'static str,
    pub tooltip_on: &'static str,
    pub tooltip_standby: &'static str,
    pub tooltip_off: &'static str,
    pub mic_on: &'static str,
    pub mic_off: &'static str,
    pub status_mic_only: &'static str,
    pub pause_video: &'static str,
    pub resume_video: &'static str,
}

pub fn tray(language: &str) -> TrayTexts {
    let [on, off, open, quit, tooltip_on, tooltip_standby, tooltip_off, mic_on, mic_off, status_mic_only, pause_video, resume_video] = match language {
        "ru" => [
            "Включить камеру", "Выключить камеру", "Открыть Plugcam", "Выход",
            "Plugcam — камера включена", "Plugcam — ожидание приложения", "Plugcam — камера выключена",
            "Включить микрофон", "Выключить микрофон", "Микрофон включён",
            "Приостановить видео", "Возобновить видео",
        ],
        "uk" => [
            "Увімкнути камеру", "Вимкнути камеру", "Відкрити Plugcam", "Вихід",
            "Plugcam — камеру увімкнено", "Plugcam — очікування програми", "Plugcam — камеру вимкнено",
            "Увімкнути мікрофон", "Вимкнути мікрофон", "Мікрофон увімкнено",
            "Призупинити відео", "Відновити відео",
        ],
        "de" => [
            "Kamera einschalten", "Kamera ausschalten", "Plugcam öffnen", "Beenden",
            "Plugcam – Kamera an", "Plugcam – wartet auf eine App", "Plugcam – Kamera aus",
            "Mikrofon einschalten", "Mikrofon ausschalten", "Mikrofon an",
            "Video pausieren", "Video fortsetzen",
        ],
        "fr" => [
            "Allumer la caméra", "Éteindre la caméra", "Ouvrir Plugcam", "Quitter",
            "Plugcam — caméra allumée", "Plugcam — en attente d’une application", "Plugcam — caméra éteinte",
            "Activer le micro", "Désactiver le micro", "Micro activé",
            "Mettre la vidéo en pause", "Reprendre la vidéo",
        ],
        "es" => [
            "Encender cámara", "Apagar cámara", "Abrir Plugcam", "Salir",
            "Plugcam: cámara encendida", "Plugcam: esperando una aplicación", "Plugcam: cámara apagada",
            "Activar micrófono", "Desactivar micrófono", "Micrófono activado",
            "Pausar vídeo", "Reanudar vídeo",
        ],
        "pt-BR" => [
            "Ligar câmera", "Desligar câmera", "Abrir o Plugcam", "Sair",
            "Plugcam — câmera ligada", "Plugcam — aguardando um app", "Plugcam — câmera desligada",
            "Ligar microfone", "Desligar microfone", "Microfone ligado",
            "Pausar vídeo", "Retomar vídeo",
        ],
        "it" => [
            "Accendi fotocamera", "Spegni fotocamera", "Apri Plugcam", "Esci",
            "Plugcam — fotocamera accesa", "Plugcam — in attesa di un’app", "Plugcam — fotocamera spenta",
            "Attiva microfono", "Disattiva microfono", "Microfono attivo",
            "Metti in pausa il video", "Riprendi il video",
        ],
        "pl" => [
            "Włącz kamerę", "Wyłącz kamerę", "Otwórz Plugcam", "Zakończ",
            "Plugcam — kamera włączona", "Plugcam — oczekiwanie na aplikację", "Plugcam — kamera wyłączona",
            "Włącz mikrofon", "Wyłącz mikrofon", "Mikrofon włączony",
            "Wstrzymaj wideo", "Wznów wideo",
        ],
        "tr" => [
            "Kamerayı aç", "Kamerayı kapat", "Plugcam’i aç", "Çıkış",
            "Plugcam — kamera açık", "Plugcam — uygulama bekleniyor", "Plugcam — kamera kapalı",
            "Mikrofonu aç", "Mikrofonu kapat", "Mikrofon açık",
            "Videoyu duraklat", "Videoyu sürdür",
        ],
        "zh-CN" => [
            "打开摄像头", "关闭摄像头", "打开 Plugcam", "退出",
            "Plugcam — 摄像头已打开", "Plugcam — 等待应用调用", "Plugcam — 摄像头已关闭",
            "打开麦克风", "关闭麦克风", "麦克风已打开",
            "暂停视频", "恢复视频",
        ],
        "ja" => [
            "カメラをオン", "カメラをオフ", "Plugcam を開く", "終了",
            "Plugcam — カメラ オン", "Plugcam — アプリ待機中", "Plugcam — カメラ オフ",
            "マイクをオン", "マイクをオフ", "マイク オン",
            "ビデオを一時停止", "ビデオを再開",
        ],
        "ko" => [
            "카메라 켜기", "카메라 끄기", "Plugcam 열기", "종료",
            "Plugcam — 카메라 켜짐", "Plugcam — 앱 대기 중", "Plugcam — 카메라 꺼짐",
            "마이크 켜기", "마이크 끄기", "마이크 켜짐",
            "비디오 일시 중지", "비디오 다시 시작",
        ],
        _ => [
            "Turn camera on", "Turn camera off", "Open Plugcam", "Quit",
            "Plugcam — camera on", "Plugcam — waiting for an app", "Plugcam — camera off",
            "Turn microphone on", "Turn microphone off", "Microphone on",
            "Pause video", "Resume video",
        ],
    };
    TrayTexts { on, off, open, quit, tooltip_on, tooltip_standby, tooltip_off, mic_on, mic_off, status_mic_only, pause_video, resume_video }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_choice_then_system() {
        assert_eq!(resolve(Some("de"), "ru-RU"), "de");
        assert_eq!(resolve(Some("pt-br"), "en-US"), "pt-BR");
        assert_eq!(resolve(Some("xx"), "ru-RU"), "ru");
        assert_eq!(resolve(None, "pt-PT"), "pt-BR");
        assert_eq!(resolve(None, "zh-Hans-CN"), "zh-CN");
        assert_eq!(resolve(None, "ja_JP"), "ja");
        assert_eq!(resolve(None, "nl-NL"), "en");
        assert_eq!(resolve(None, ""), "en");
    }

    #[test]
    fn every_language_has_tray_texts() {
        let en = tray("en");
        for &code in SUPPORTED_LANGUAGES {
            let t = tray(code);
            assert!(!t.mic_on.is_empty() && !t.mic_off.is_empty() && !t.status_mic_only.is_empty(), "{code}");
            assert!(!t.pause_video.is_empty() && !t.resume_video.is_empty(), "{code}");
            assert!(!t.tooltip_standby.is_empty(), "{code}");
            assert_ne!(t.pause_video, t.resume_video, "{code}");
            if code != "en" {
                assert_ne!(t.quit, en.quit, "{code}");
                assert_ne!(t.tooltip_standby, en.tooltip_standby, "{code}");
                assert_ne!(t.mic_on, en.mic_on, "{code}");
                assert_ne!(t.mic_off, en.mic_off, "{code}");
                assert_ne!(t.status_mic_only, en.status_mic_only, "{code}");
                assert_ne!(t.pause_video, en.pause_video, "{code}");
                assert_ne!(t.resume_video, en.resume_video, "{code}");
            }
        }
    }
}
