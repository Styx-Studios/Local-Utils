//! Local Utils — utilitários do cotidiano 100% locais e offline.
//! Um binário leve, ancorado pelo gerenciador de clipboard residente na
//! bandeja; os demais utilitários são abas on-demand (só inicializam quando
//! abertas: Clipboard, Captura de tela, Sistema, Ferramentas, Notas, Cor e
//! Converter). Idioma e tema são do próprio app (`i18n`, `prefs`, `theme`).

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod alarm_sound;
mod app;
mod autostart;
mod capture;
mod clipboard;
mod clipboard_ui;
mod convert;
mod history;
mod hotkey;
mod i18n;
mod ocr;
mod options;
mod paste;
mod picker;
mod pickers;
mod popup;
mod prefs;
mod shot_editor;
mod system;
mod theme;
mod tools;
mod tools_calc;
mod tools_clock;
mod tools_dev;
mod tools_notes;
mod tools_units;
mod transfer;
mod tray;
mod ui;
mod workarea;

#[cfg(windows)]
mod winctl;

use std::{path::Path, process::ExitCode};

use craft_platform::graphics::{FailureText, Launch, OpenGlProbe};
use eframe::egui;

/// O menor tamanho da janela: a largura e a altura em que `app::ui_tests` mede cada aba e diálogo
/// (o teste `the_window_cannot_be_resized_below_the_size_the_dialogs_are_measured_at` cobra a relação).
const MIN_INNER_SIZE: [f32; 2] = [340.0, 680.0];

/// Ícone da janela (além do .exe cunhado no build.rs — Windows pega os
/// dois; AppImage/desktop só vendo com o PNG do pacote). Também é o ícone da
/// bandeja (`tray.rs`).
pub(crate) const ICON_PNG: &[u8] = include_bytes!("../icons/icon.png");

/// Decodifica o PNG do ícone pra `IconData` (o `.with_icon` do egui).
fn load_icon() -> Option<egui::IconData> {
    let img = image::load_from_memory(ICON_PNG).ok()?;
    let rgba = img.to_rgba8().into_raw();
    Some(egui::IconData { width: img.width(), height: img.height(), rgba })
}

fn main() -> ExitCode {
    // First of all. Windows: `Launch` may start a copy of this program just to see whether the OpenGL driver
    // loads; in that copy this ends the process. Whatever came before would run in the copy too: the
    // single-instance lock below would call the window of the app that started it.
    let opengl = craft_platform::graphics::answer_opengl_probe();

    // Windows: o helper de update é uma CÓPIA deste programa iniciada com
    // `--finish-update` (craft_update). Roda ANTES de tudo — inclusive da
    // guarda de instância única abaixo, que o helper não pode bloquear (ele
    // espera o app sair e instala por conta própria).
    #[cfg(windows)]
    if let Some(result) = craft_update::self_update::finish(&craft_update::suite::LOCALUTILS, &std::env::args_os().skip(1).collect::<Vec<_>>()) {
        std::process::exit(i32::from(result.is_err()));
    }

    // ── single-instance (só Windows — é lá que o X esconde pra bandeja) ──
    // Mesmo desenho do local-keys: lock de ARQUIVO (`File::try_lock` — o
    // kernel libera sozinho em crash) + flag "mostra-te" consumida pela
    // thread da bandeja. Sem isso, abrir pelo ícone de novo cria uma segunda
    // instância (e segunda bandeja) em vez de acordar a que já existe.
    #[cfg(windows)]
    {
        match single_instance(&prefs::config_dir(app::APP_ID)) {
            Instance::Second => return ExitCode::SUCCESS,    // a bandeja do primeiro atende a flag e mostra
            Instance::First(lock) => std::mem::forget(lock), // lock vive até o processo morrer
        }
    }

    let cfg = prefs::load(app::APP_ID);

    let mut viewport = egui::ViewportBuilder::default().with_title("Local Utils").with_inner_size([980.0, 680.0]).with_min_inner_size(MIN_INNER_SIZE);
    // Soltar arquivos na janela (aba Converter): o winit já liga por padrão no
    // Windows, mas explicitamos — é requisito da aba, não um detalhe do SO.
    viewport = viewport.with_drag_and_drop(true);
    // Ícone da janela (o .exe já cunha o mesmo no build.rs — Resources).
    if let Some(icon) = load_icon() {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    launch(opengl, &cfg, &prefs::config_dir(app::APP_ID)).run_to_exit_code(
        options,
        Box::new(move |cc| {
            // O carregador de SVG dos ícones da suíte (craft-icons).
            egui_extras::install_image_loaders(&cc.egui_ctx);
            theme::apply(&cc.egui_ctx, cfg.mode());
            // Linux: a escolha clara/escura do desktop, que o winit não informa.
            craft_desktop_theme::follow(&cc.egui_ctx);
            let mut utils = app::UtilsApp::new(cfg);
            // Check de update no arranque: achou release nova, o prompt do
            // updater abre sozinho (craft_update::dialog).
            utils.check_at_start(&cc.egui_ctx);
            Ok(Box::new(utils))
        }),
    )
}

/// What a start of the app finds.
#[cfg(windows)]
enum Instance {
    /// No other is running. The lock lasts as long as the file is open; `None` when it can't be opened, and the
    /// app runs unguarded, which is better than not running.
    First(Option<std::fs::File>),
    /// Another holds the lock, and was asked to show itself.
    Second,
}

/// Takes the single-instance lock in `dir`, the settings folder, or calls the instance that has it.
#[cfg(windows)]
fn single_instance(dir: &Path) -> Instance {
    let _ = std::fs::create_dir_all(dir);
    let Ok(lock) = std::fs::OpenOptions::new().create(true).write(true).truncate(false).open(dir.join("instance.lock")) else {
        return Instance::First(None);
    };
    if lock.try_lock().is_ok() {
        return Instance::First(Some(lock));
    }
    let _ = std::fs::write(dir.join("show.flag"), b"1");
    Instance::Second
}

/// How the window opens. On Windows: never Vulkan, OpenGL only where DirectX 12 has no usable GPU and its driver
/// loads in a copy of the app, and a second start when the first finds no graphics. When nothing opens, a message
/// says so, in the language of the settings: this sets it, for the interface as well. The record of the start's
/// graphics goes to `settings`, the app's settings folder (the app has no log).
fn launch(opengl: OpenGlProbe, cfg: &prefs::Prefs, settings: &Path) -> Launch {
    i18n::set_language(&cfg.language);
    // A relative folder (no profile in the environment) would leave the file wherever the app was started from.
    let record = settings.is_absolute().then(|| settings.join("graphics.log"));
    Launch::new(app::APP_ID)
        .probe_opengl(opengl)
        .record_in(record)
        .failure_text(FailureText::default().translated(|source| i18n::tr_text(source).to_owned()))
}

/// Abre a página da release no navegador — ação "Download" do prompt do
/// updater, para instalações que não se auto-atualizam (zip solto, dev build).
pub(crate) fn open_url(url: &str) {
    #[cfg(windows)]
    {
        use windows::Win32::UI::Shell::ShellExecuteW;
        use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
        use windows::core::{HSTRING, PCWSTR};
        let verb = HSTRING::from("open");
        let file = HSTRING::from(url);
        // > 32 = lançou.
        let res = unsafe { ShellExecuteW(None, PCWSTR(verb.as_ptr()), PCWSTR(file.as_ptr()), PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL) };
        if res.0 as usize <= 32 {
            eprintln!("update: ShellExecute ao abrir {url}: código {}", res.0 as usize);
        }
    }
    #[cfg(not(windows))]
    {
        if let Err(e) = std::process::Command::new("xdg-open").arg(url).spawn() {
            eprintln!("update: xdg-open {url}: {e}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The copy of the app that tries the OpenGL driver runs `main` down to that line, so nothing may come
    /// before it: the single-instance lock, there, would call the window of the app that is open.
    #[test]
    fn main_answers_the_opengl_probe_first() {
        assert_eq!(craft_platform::graphics::main_answers_first(include_str!("main.rs")), Ok(()));
    }

    /// Every line of the message of a window that never opens is in both catalogs.
    #[test]
    fn the_message_of_a_window_that_never_opens_is_translated() {
        for code in i18n::LANGUAGES {
            i18n::set_language(code);
            let _ = FailureText::default().translated(|source| {
                assert!(code == "en" || i18n::tr_text(source) != source, "{code}: no translation of {source:?}");
                String::new()
            });
        }
        i18n::set_language("en");
    }

    /// The language of the settings holds before there is a window: for the message above, the tray menu and the
    /// first frame. The record goes to the settings folder, and nowhere without one.
    #[test]
    fn the_launch_speaks_the_language_of_the_settings() {
        let folder = std::env::temp_dir().join("local-utils-launch");
        for (code, title, clipboard) in [("pt-br", "O {app} não abriu", "Área de transferência"), ("en", "{app} could not start", "Clipboard")] {
            let cfg = prefs::Prefs::new(code, craft_icons::ThemeMode::System);
            let launch = format!("{:?}", launch(craft_platform::graphics::answer_opengl_probe(), &cfg, &folder));
            assert!(launch.contains(title), "{code}: {launch}");
            assert!(launch.contains("graphics.log"), "{launch}");
            assert!(launch.contains("OpenGlProbe"), "{launch}");
            assert_eq!(i18n::tr("Clipboard"), clipboard);
        }
        let cfg = prefs::Prefs::new("en", craft_icons::ThemeMode::System);
        let relative = format!("{:?}", launch(craft_platform::graphics::answer_opengl_probe(), &cfg, std::path::Path::new("local-utils")));
        assert!(!relative.contains("graphics.log"), "a relative folder leaves the file wherever the app was started from: {relative}");
    }

    /// A second start asks the first one to show itself and goes no further; the first asks nothing. Tried on
    /// the function and not on the program: run without the guard, the program would open its window.
    #[cfg(windows)]
    #[test]
    fn a_second_start_calls_the_first() {
        let folder = std::env::temp_dir().join(format!("local-utils-instance-{}", history::new_id()));
        let flag = folder.join("show.flag");
        let first = single_instance(&folder);
        assert!(matches!(first, Instance::First(Some(_))));
        assert!(!flag.exists(), "the first start called itself");
        assert!(matches!(single_instance(&folder), Instance::Second));
        assert!(flag.exists(), "the first was not called");
        drop(first);
        assert!(matches!(single_instance(&folder), Instance::First(Some(_))), "the lock ends with its holder");
        std::fs::remove_dir_all(&folder).expect("temp dir");
    }
}
