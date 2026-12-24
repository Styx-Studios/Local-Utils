//! Testes de UI sem janela (egui_kittest) da casca da suíte: o botão de tema, a engrenagem, a lupa, as
//! Configurações e a paleta. O app de teste não sobe monitor de clipboard, bandeja nem atalho global, e nenhum
//! teste toca o config.json ou o histórico reais nem a rede.

use std::path::{Path, PathBuf};
use std::sync::mpsc::channel;

use crate::prefs::Prefs;
use craft_icons::ThemeMode;
use craft_update::updater::Action;
use egui::accesskit::{Role, Toggled};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};

use super::{Tab, UtilsApp};
use crate::history::History;
use crate::tools::SubTab;

/// A largura mínima da janela ([`crate::MIN_INNER_SIZE`]): as capturas e os testes de aba e diálogo usam esta
/// largura, e o `with_min_inner_size` não deixa a janela descer abaixo dela.
const NARROW: f32 = 340.0;

/// A altura do mínimo da janela ([`crate::MIN_INNER_SIZE`]): abas e diálogos têm de caber nela.
const HEIGHT: f32 = 680.0;

/// Pasta temporária própria do teste (config.json e history.json de teste vão para lá).
fn scratch(name: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    std::env::temp_dir().join(format!("local-utils-ui-{name}-{nanos}"))
}

/// O app inteiro, mas sem as peças do sistema: histórico vazio, sem monitor, sem bandeja, sem atalho global.
fn app(name: &str, cfg: Prefs) -> UtilsApp {
    let (_tx, tray_rx) = channel();
    let dir = scratch(name);
    let mut app = UtilsApp::assemble(
        cfg,
        dir.clone(),
        History::default(),
        None,
        #[cfg(windows)]
        None,
        tray_rx,
        None,
    );
    // Without folders of its own, the updater takes the window lock in the real ones.
    app.updater = craft_update::updater::Updater::new(&craft_update::suite::LOCALUTILS, super::CURRENT_VERSION)
        .with_paths(craft_update::Paths::under(&dir.join("updater")));
    app
}

fn harness_sized(app: UtilsApp, width: f32) -> Harness<'static, UtilsApp> {
    Harness::builder().with_size(egui::vec2(width, HEIGHT)).with_step_dt(1.0 / 60.0).build_ui_state(
        move |ui, app: &mut UtilsApp| {
            egui_extras::install_image_loaders(ui.ctx());
            crate::i18n::set_language(&app.cfg.language);
            crate::theme::apply(ui.ctx(), app.cfg.mode());
            app.frame(ui);
        },
        app,
    )
}

fn harness(app: UtilsApp) -> Harness<'static, UtilsApp> {
    harness_sized(app, 980.0)
}

/// Os botões da barra de cima, da esquerda para a direita (só os pequenos: os de texto das abas ficam de fora).
fn bar_buttons(harness: &Harness<'_, UtilsApp>) -> Vec<egui::Rect> {
    let mut rects: Vec<egui::Rect> =
        harness.get_all_by_role(Role::Button).map(|node| node.rect()).filter(|rect| rect.min.y < 34.0 && rect.width() < 40.0).collect();
    rects.sort_by(|a, b| a.min.x.total_cmp(&b.min.x));
    rects
}

fn click_at(harness: &mut Harness<'_, UtilsApp>, pos: egui::Pos2) {
    let push = |harness: &mut Harness<'_, UtilsApp>, event: egui::Event| harness.input_mut().events.push(event);
    push(harness, egui::Event::PointerMoved(pos));
    harness.run_steps(1);
    let button = egui::PointerButton::Primary;
    push(harness, egui::Event::PointerButton { pos, button, pressed: true, modifiers: egui::Modifiers::default() });
    harness.run_steps(1);
    push(harness, egui::Event::PointerButton { pos, button, pressed: false, modifiers: egui::Modifiers::default() });
    harness.run_steps(2);
}

/// Clica num dos três botões da suíte, contando da DIREITA: 0 = engrenagem, 1 = tema, 2 = lupa.
fn click_bar(harness: &mut Harness<'_, UtilsApp>, from_right: usize) {
    let rects = bar_buttons(harness);
    assert!(rects.len() > from_right, "a barra não tem o botão {from_right}: {rects:?}");
    click_at(harness, rects[rects.len() - 1 - from_right].center());
}

const GEAR: usize = 0;
const THEME: usize = 1;
const SEARCH: usize = 2;

fn press(harness: &mut Harness<'_, UtilsApp>, key: egui::Key, modifiers: egui::Modifiers) {
    for pressed in [true, false] {
        harness.input_mut().events.push(egui::Event::Key { key, physical_key: None, pressed, repeat: false, modifiers });
    }
    harness.run_steps(2);
}

fn run_palette(harness: &mut Harness<'_, UtilsApp>, query: &str) {
    press(harness, egui::Key::K, egui::Modifiers::COMMAND);
    harness.input_mut().events.push(egui::Event::Text(query.into()));
    harness.run_steps(2);
    press(harness, egui::Key::Enter, egui::Modifiers::NONE);
}

fn shot(harness: &mut Harness<'_, UtilsApp>, name: &str) {
    if std::env::var_os("LOCALUTILS_QA_RENDER").is_none() {
        return;
    }
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/qa-casca");
    if std::fs::create_dir_all(&directory).is_err() {
        return;
    }
    if let Ok(image) = harness.render() {
        let _ = image.save(directory.join(format!("{name}.png")));
    }
}

/// O botão de tema da barra gira Automático -> Claro -> Escuro -> Automático e grava a escolha.
#[test]
fn the_theme_button_cycles_the_three_modes() {
    let mut harness = harness(app("theme", Prefs::default()));
    assert_eq!(harness.state().cfg.mode(), ThemeMode::System);
    click_bar(&mut harness, THEME);
    assert_eq!(harness.state().cfg.mode(), ThemeMode::Light);
    click_bar(&mut harness, THEME);
    assert_eq!(harness.state().cfg.mode(), ThemeMode::Dark);
    click_bar(&mut harness, THEME);
    assert_eq!(harness.state().cfg.mode(), ThemeMode::System);
    // Cada troca foi gravada: o arquivo de teste (nunca o real) guarda o modo atual.
    let saved = crate::prefs::load_from(&harness.state().config_file());
    assert_eq!(saved.mode(), ThemeMode::System);
}

/// Uma preferência de tema gravada por versões antigas (id que a casca não conhece) abre no Automático.
#[test]
fn an_old_theme_id_falls_back_to_automatic() {
    let dir = scratch("old-theme");
    std::fs::create_dir_all(&dir).expect("temp dir");
    let file = dir.join("config.json");
    std::fs::write(&file, r#"{"theme":"PunkPrincess","lang":"En"}"#).expect("write config");
    let cfg = crate::prefs::load_from(&file);
    assert_eq!(cfg.mode(), ThemeMode::System);
    assert_eq!(cfg.language, "en");
}

/// A engrenagem abre as Configurações; lá o tema vira pelas três opções e o idioma troca.
#[test]
fn the_gear_opens_settings_with_language_and_theme() {
    let mut harness = harness(app("gear", Prefs::new("en", ThemeMode::Dark)));
    click_bar(&mut harness, GEAR);
    // O diálogo se centraliza depois da primeira medida: espera o layout assentar antes de ler posições.
    harness.run_steps(4);
    assert!(harness.state().options.is_open());
    harness.get_by_label("About Local Utils");
    shot(&mut harness, "settings-dark");
    let light = harness.get_by_label("Light").rect();
    click_at(&mut harness, light.center());
    assert_eq!(harness.state().cfg.mode(), ThemeMode::Light);
    let automatic = harness.get_by_label("Automatic").rect();
    click_at(&mut harness, automatic.center());
    assert_eq!(harness.state().cfg.mode(), ThemeMode::System);
    // O idioma sai da barra e mora aqui: o combo troca para o português.
    harness.get_by_role(Role::ComboBox).click();
    harness.run_steps(2);
    harness.get_by_label("Português (Brasil)").click();
    harness.run_steps(2);
    assert_eq!(harness.state().cfg.language, "pt-br");
    harness.get_by_label("Sobre o Local Utils");
    // Esc fecha a janela.
    press(&mut harness, egui::Key::Escape, egui::Modifiers::NONE);
    assert!(!harness.state().options.is_open());
}

/// A engrenagem abre as Configurações; a caixa "Check for updates at startup" vem marcada e, desmarcada,
/// desliga e grava a verificação do arranque (o check manual continua no mesmo diálogo).
#[test]
fn unchecking_the_startup_update_check_turns_it_off() {
    let mut harness = harness(app("startup-check", Prefs::new("en", ThemeMode::Dark)));
    click_bar(&mut harness, GEAR);
    harness.run_steps(4);
    {
        let checkbox = harness.get_by_label("Check for updates at startup");
        assert_eq!(checkbox.accesskit_node().data().toggled(), Some(Toggled::True), "ligada por padrão");
        checkbox.click_accesskit();
    }
    harness.run_steps(2);
    assert_eq!(harness.get_by_label("Check for updates at startup").accesskit_node().data().toggled(), Some(Toggled::False));
    assert!(!harness.state().cfg.check_updates_at_startup);
    // O caminho de gravação é o mesmo do idioma e do tema: o config.json de teste guarda a escolha.
    let saved = crate::prefs::load_from(&harness.state().config_file());
    assert!(!saved.check_updates_at_startup);
    // O "Check for Updates…" continua disponível para a verificação manual.
    harness.get_by_label("Check for Updates…");
}

/// A verificação do arranque obedece à opção de Configurações: ligada por padrão, não roda quando a
/// pessoa a desliga. (A decisão é testada isolada: chamá-la de verdade dispara uma consulta de rede.)
#[test]
fn the_startup_update_check_follows_the_preference() {
    let cfg = Prefs::new("en", ThemeMode::Dark);
    assert!(UtilsApp::wants_the_startup_update_check(&cfg), "ligada por padrão");
    let cfg = Prefs { check_updates_at_startup: false, ..cfg };
    assert!(!UtilsApp::wants_the_startup_update_check(&cfg), "rodaria com a opção desligada");
}

/// A lupa e o Ctrl+K abrem a paleta; Enter roda o comando escolhido.
#[test]
fn the_search_icon_and_ctrl_k_open_the_palette_and_run_a_command() {
    let mut harness = harness(app("palette", Prefs::new("en", ThemeMode::Light)));
    assert!(!harness.state().palette.is_open());
    click_bar(&mut harness, SEARCH);
    assert!(harness.state().palette.is_open());
    press(&mut harness, egui::Key::Escape, egui::Modifiers::NONE);
    assert!(!harness.state().palette.is_open());

    run_palette(&mut harness, "about");
    assert!(!harness.state().palette.is_open());
    assert!(harness.state().options.is_open(), "About abre as Configurações");
}

/// Um comando da paleta troca de aba e outro abre uma sub-aba de Ferramentas.
#[test]
fn palette_commands_open_tabs_and_tools() {
    let mut harness = harness(app("tabs", Prefs::new("en", ThemeMode::Dark)));
    assert!(harness.state().tab == Tab::Clipboard);
    run_palette(&mut harness, "color");
    assert!(harness.state().tab == Tab::Cor);
    run_palette(&mut harness, "calculator");
    assert!(harness.state().tab == Tab::Tools);
    run_palette(&mut harness, "Theme: Dark");
    assert_eq!(harness.state().cfg.mode(), ThemeMode::Dark);
}

/// "Exit" na paleta pede o encerramento (o quadro seguinte responde com Close).
#[test]
fn exit_in_the_palette_asks_to_quit() {
    let mut harness = harness(app("exit", Prefs::new("en", ThemeMode::Dark)));
    run_palette(&mut harness, "exit");
    // O pedido já foi atendido no quadro seguinte: o flag volta a falso e o fechamento real foi liberado.
    harness.run_steps(2);
    assert!(!harness.state().quit);
}

/// Os comandos que dependem do sistema só ficam ligados onde existem (captura e conta-gotas: Windows).
#[test]
fn system_commands_follow_the_platform() {
    let app = app("platform", Prefs::default());
    for command in app.commands() {
        if matches!(command.id.as_str(), "capture.screen" | "color.pick") {
            assert_eq!(command.enabled, cfg!(windows), "{}", command.id);
        } else {
            assert!(command.enabled, "{} deveria estar ligado", command.id);
        }
    }
}

/// Com a paleta aberta a lista do Clipboard fica quieta: o Delete não remove a entrada com foco.
#[test]
fn the_clipboard_list_stays_quiet_while_the_palette_is_open() {
    let mut app = app("quiet", Prefs::new("en", ThemeMode::Light));
    app.history.push(crate::history::Entry {
        id: 1,
        ts_ms: 1,
        kind: crate::history::Kind::Text,
        text: Some("uma cópia".into()),
        ..Default::default()
    });
    let mut harness = harness(app);
    harness.run_steps(2);
    let before = harness.state().history.len();
    click_bar(&mut harness, SEARCH);
    assert!(harness.state().palette.is_open());
    press(&mut harness, egui::Key::ArrowDown, egui::Modifiers::NONE);
    press(&mut harness, egui::Key::Delete, egui::Modifiers::NONE);
    assert_eq!(harness.state().history.len(), before);
}

/// Os três botões da suíte ficam inteiros, na ordem certa e dentro da janela, na largura estreita e na larga.
#[test]
fn the_top_bar_buttons_fit_narrow_and_wide_windows() {
    for width in [NARROW, 600.0, 1100.0] {
        let mut harness = harness_sized(app("narrow", Prefs::new("pt-br", ThemeMode::Light)), width);
        harness.run_steps(2);
        let rects = bar_buttons(&harness);
        assert_eq!(rects.len(), 3, "{width}: a barra tem lupa, tema e engrenagem: {rects:?}");
        for pair in rects.windows(2) {
            assert!(pair[0].max.x <= pair[1].min.x + 0.5, "{width}: botões se sobrepõem: {pair:?}");
        }
        assert!(rects.iter().all(|r| r.min.x >= 0.0 && r.max.x <= width), "{width}: botão fora da janela: {rects:?}");
    }
}

// ── Largura mínima, nomes acessíveis e conteúdo de verdade ────────────────────────────────────────────────

/// O app com a lista cheia: textos curtos, longos e sem espaço, rico, arquivos com caminho comprido e um fixado.
fn loaded(name: &str, prefs: Prefs) -> UtilsApp {
    use crate::history::{Entry, Kind};
    let mut app = app(name, prefs);
    let long_path = r"C:\Users\Joao\Documents\Projetos\relatorio-trimestral-com-um-nome-muito-comprido-mesmo-final-v7.xlsx";
    let entries = [
        Entry { id: 1, ts_ms: 1_000, kind: Kind::Text, text: Some("uma cópia curta".into()), ..Default::default() },
        Entry { id: 2, ts_ms: 2_000, kind: Kind::Text, text: Some("a".repeat(240)), pinned: true, ..Default::default() },
        Entry { id: 3, ts_ms: 3_000, kind: Kind::Text, text: Some("várias linhas\nsegunda linha\nterceira".into()), ..Default::default() },
        Entry { id: 4, ts_ms: 4_000, kind: Kind::Html, text: Some("<p>texto <b>rico</b></p>".into()), ..Default::default() },
        Entry { id: 5, ts_ms: 5_000, kind: Kind::Files, files: Some(vec![long_path.into()]), ..Default::default() },
    ];
    for entry in entries {
        app.history.push(entry);
    }
    app
}

/// Nenhum nó da tela (nem de diálogo) passa da borda de uma janela de `width`×[`HEIGHT`].
///
/// O corpo de um painel mais alto que a janela rola, com o título e o rodapé fora do
/// `ScrollArea`. O accesskit anuncia o conteúdo rolado com o rect sem recorte, então o que sai da
/// janela por baixo só é aceito quando é conteúdo de um corpo que rola: o nó tem de vir ANTES da
/// última barra de rolagem vertical da árvore (as barras são desenhadas depois do conteúdo, e o
/// rodapé depois delas) e viver na coluna que a barra rola. O que vier depois da última barra é
/// casca: essa cabe inteira. Nada pode ficar acima da janela nem passar das laterais.
fn assert_fits(harness: &Harness<'_, UtilsApp>, width: f32, what: &str) {
    const TOL: f64 = 0.5;
    let (w, h) = (f64::from(width), f64::from(HEIGHT));
    let nodes: Vec<_> = harness.root().children_recursive().collect();
    let last_bar = nodes.iter().rposition(|node| {
        let Some(rect) = node.accesskit_node().bounding_box() else { return false };
        let vertical = rect.y1 - rect.y0 > rect.x1 - rect.x0;
        node.accesskit_node().role() == Role::ScrollBar && vertical && rect.y0 >= -TOL && rect.y1 <= h + TOL
    });
    for (i, node) in nodes.iter().enumerate() {
        let Some(rect) = node.accesskit_node().bounding_box() else { continue };
        let role = node.accesskit_node().role();
        // O texto de um campo é cortado pelo próprio campo (que é conferido): só o campo conta.
        if rect.width() <= 0.0 || role == Role::TextRun {
            continue;
        }
        let label = node.accesskit_node().label().unwrap_or_default();
        assert!(rect.x0 >= -TOL && rect.x1 <= w + TOL, "{what}: {role:?} {label:?} fora da janela de {width}: {rect:?}");
        assert!(rect.y0 >= -TOL, "{what}: {role:?} {label:?} acima da janela: {rect:?}");
        if role == Role::ScrollBar {
            assert!(rect.y1 <= h + TOL, "{what}: {role:?} {label:?} abaixo da janela de {HEIGHT}: {rect:?}");
            continue;
        }
        if rect.y1 <= h + TOL {
            continue;
        }
        let bar = last_bar.unwrap_or_else(|| panic!("{what}: {role:?} {label:?} abaixo da janela de {HEIGHT}: {rect:?}"));
        assert!(i < bar, "{what}: {role:?} {label:?} abaixo da janela, depois do rodapé: {rect:?}");
        let bar = nodes[bar].accesskit_node().bounding_box().expect("a barra tem rect");
        assert!(rect.x1 <= bar.x1 + TOL, "{what}: {role:?} {label:?} abaixo da janela, fora da coluna que rola: {rect:?}");
    }
}

type Setup = fn(&mut UtilsApp);

/// Cada aba, e cada sub-aba de Ferramentas, montada com conteúdo.
fn tab_setups() -> Vec<(&'static str, Setup)> {
    vec![
        ("clipboard", |app| app.tab = Tab::Clipboard),
        ("screenshot", |app| {
            app.tab = Tab::Screenshot;
            app.shot = Some(crate::shot_editor::Shot::new(image::RgbaImage::from_pixel(640, 360, image::Rgba([80, 120, 200, 255]))));
        }),
        ("system", |app| app.tab = Tab::Sistema),
        ("tools-clock", |app| {
            app.tab = Tab::Tools;
            app.tools.select(SubTab::Clock);
        }),
        ("tools-calc", |app| {
            app.tab = Tab::Tools;
            app.tools.select(SubTab::Calc);
        }),
        ("tools-units", |app| {
            app.tab = Tab::Tools;
            app.tools.select(SubTab::Units);
        }),
        ("tools-dev", |app| {
            app.tab = Tab::Tools;
            app.tools.select(SubTab::Dev);
        }),
        ("notes", |app| {
            app.tab = Tab::Scratchpad;
            app.cfg.notes = "uma nota com texto\nem duas linhas".into();
        }),
        ("color", |app| app.tab = Tab::Cor),
        ("convert", |app| {
            app.tab = Tab::Converter;
            let dir = scratch("convert-files");
            std::fs::create_dir_all(&dir).expect("pasta");
            let long = dir.join("fotografia-das-ferias-na-praia-com-um-nome-de-arquivo-bem-comprido-demais.png");
            image::RgbaImage::from_pixel(8, 8, image::Rgba([200, 60, 60, 255])).save(&long).expect("png");
            let short = dir.join("foto.png");
            image::RgbaImage::from_pixel(8, 8, image::Rgba([60, 60, 200, 255])).save(&short).expect("png");
            let text = dir.join("notas.txt");
            std::fs::write(&text, "não é imagem").expect("txt");
            app.convert.enqueue([long, short, text]);
        }),
    ]
}

/// Cada diálogo e janela do app.
fn dialog_setups() -> Vec<(&'static str, Setup)> {
    vec![
        ("settings", |app| app.open_settings()),
        ("clip-edit", |app| app.clip_ui.open_edit(2, &"a".repeat(240))),
        ("clip-qr", |app| app.clip_ui.open_qr("https://exemplo.com/um/caminho/qualquer")),
        ("clip-ocr", |app| app.clip_ui.show_ocr(1, "texto lido da imagem pelo OCR, numa linha só bem comprida para forçar a quebra".into())),
        ("clip-clear", |app| app.clip_ui.open_clear()),
        ("alarm-new", |app| {
            app.tab = Tab::Tools;
            app.tools.open_alarm();
        }),
        ("end-process", |app| {
            app.tab = Tab::Sistema;
            app.system.ask_kill(4242, "um-processo-com-nome-bem-comprido-mesmo.exe");
        }),
        ("update-note", |app| app.update_note = Some("atualizado (0.6.13)".into())),
    ]
}

/// A janela não desce abaixo do tamanho em que abas e diálogos são medidos: um mínimo menor (ou nenhum)
/// deixaria a aba cortada, e os testes de encaixe não veriam, porque medem na largura de [`NARROW`].
#[test]
fn the_window_cannot_be_resized_below_the_size_the_dialogs_are_measured_at() {
    let [width, height] = crate::MIN_INNER_SIZE;
    assert!(width >= NARROW && height >= HEIGHT, "mínimo {width}x{height} é menor que a janela dos testes {NARROW}x{HEIGHT}");
}

/// Toda aba cabe na janela mínima do teste (340×[`HEIGHT`]), em português e espanhol (os textos mais
/// longos), com conteúdo; a aba mais alta rola o corpo.
#[test]
fn every_tab_fits_the_narrow_window() {
    for (code, mode) in [("pt-br", ThemeMode::Light), ("es", ThemeMode::Dark)] {
        for (name, setup) in tab_setups() {
            let mut app = loaded("tab-narrow", Prefs::new(code, mode));
            setup(&mut app);
            let mut harness = harness_sized(app, NARROW);
            harness.run_steps(4);
            shot(&mut harness, &format!("tab-{name}-{code}-340"));
            assert_fits(&harness, NARROW, &format!("{name} ({code})"));
        }
    }
}

/// Todo diálogo cabe na janela mínima do teste (340×[`HEIGHT`]): nenhum controle passa da borda,
/// em nenhum dos dois eixos.
#[test]
fn every_dialog_fits_the_narrow_window() {
    for (code, mode) in [("pt-br", ThemeMode::Dark), ("es", ThemeMode::Light)] {
        for (name, setup) in dialog_setups() {
            let mut app = loaded("dialog-narrow", Prefs::new(code, mode));
            setup(&mut app);
            let mut harness = harness_sized(app, NARROW);
            harness.run_steps(4);
            shot(&mut harness, &format!("dialog-{name}-{code}-340"));
            assert_fits(&harness, NARROW, &format!("{name} ({code})"));
        }
    }
}

/// Todo campo de texto, caixa de combinação, valor arrastável e controle deslizante se anuncia por um nome
/// (leitor de tela), em cada aba e em cada diálogo.
#[test]
fn every_field_has_a_name() {
    let roles = [Role::TextInput, Role::MultilineTextInput, Role::PasswordInput, Role::ComboBox, Role::SpinButton, Role::Slider];
    let all = tab_setups().into_iter().chain(dialog_setups());
    for (name, setup) in all {
        let mut app = loaded("names", Prefs::new("en", ThemeMode::Light));
        setup(&mut app);
        let mut harness = harness(app);
        harness.run_steps(4);
        for node in harness.root().children_recursive() {
            let role = node.accesskit_node().role();
            if roles.contains(&role) {
                let label = node.accesskit_node().label().unwrap_or_default();
                assert!(!label.is_empty(), "{name}: {role:?} sem nome");
            }
        }
    }
}

/// O Tab chega em todo controle habilitado de cada aba e de cada diálogo (uso só pelo teclado), sem ficar
/// preso em nenhum. O nome de cada campo é conferido pelo `every_field_has_a_name` e pelo próprio kittest.
#[test]
fn tab_reaches_every_control() {
    let all = tab_setups().into_iter().chain(dialog_setups());
    let mut problems = Vec::new();
    for (name, setup) in all {
        let mut app = loaded("tab-reach", Prefs::new("en", ThemeMode::Light));
        setup(&mut app);
        let mut harness = harness(app);
        harness.run_steps(4);
        for finding in craft_a11y::not_reached_by_tab(&mut harness, &craft_a11y::Options::default()) {
            problems.push(format!("{name}: {finding}"));
        }
    }
    assert!(problems.is_empty(), "o Tab não chega em: {problems:#?}");
}

/// A barra de cima e a paleta cabem na largura mínima, com a lista cheia por baixo.
#[test]
fn the_bar_and_the_palette_fit_the_narrow_window_over_content() {
    for width in [NARROW, 480.0] {
        let mut harness = harness_sized(loaded("palette-narrow", Prefs::new("pt-br", ThemeMode::Dark)), width);
        harness.run_steps(2);
        assert_fits(&harness, width, "barra");
        click_bar(&mut harness, SEARCH);
        harness.run_steps(2);
        assert!(harness.state().palette.is_open());
        let rows: Vec<egui::Rect> = harness.get_all_by_role(Role::ListBoxOption).map(|node| node.rect()).collect();
        assert!(!rows.is_empty());
        assert_fits(&harness, width, "paleta");
    }
}

/// O que pode ser longo (caminho de arquivo, texto sem espaço) corta com reticências ANTES do ★ e dos botões.
#[test]
fn long_clipboard_text_stops_before_the_buttons() {
    let mut harness = harness_sized(loaded("long-text", Prefs::new("en", ThemeMode::Light)), NARROW);
    harness.run_steps(4);
    let stars: Vec<egui::Rect> = harness.get_all_by_label_contains("☆").chain(harness.get_all_by_label_contains("★")).map(|n| n.rect()).collect();
    assert!(!stars.is_empty());
    let star_left = stars.iter().map(|r| r.min.x).fold(f32::MAX, f32::min);
    for needle in ["aaaaaaaa", "relatorio-trimestral"] {
        let text = harness.get_by_label_contains(needle).rect();
        assert!(text.max.x <= star_left + 0.5, "{needle}: o texto {text:?} passa por baixo do ★ em {star_left}");
    }
}

/// Todo caractere que a interface pode desenhar (literais do código e catálogos) existe nas fontes: sem glyph a
/// tela mostraria a "caixinha".
#[test]
fn every_glyph_of_the_interface_exists() {
    let mut harness = harness(app("glyphs", Prefs::new("en", ThemeMode::Light)));
    harness.run_steps(2);
    let ctx = harness.ctx.clone();

    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut found: Vec<(char, String)> = Vec::new();
    for code in ["pt-br", "es"] {
        let path = root.join(format!("i18n/locales/{code}/localutils.tsv"));
        let text = std::fs::read_to_string(&path).expect("catálogo");
        // As linhas `@id` (o nome do idioma) não são texto de tela e já estão em fontes comuns; o resto é.
        for line in text.lines().filter(|line| !line.starts_with('@')) {
            found.extend(line.chars().filter(|c| !c.is_ascii()).map(|c| (c, format!("{code}: {line}"))));
        }
    }
    fn walk(dir: &Path, found: &mut Vec<(char, String)>) {
        for entry in std::fs::read_dir(dir).expect("src").flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, found);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let source = std::fs::read_to_string(&path).expect("fonte");
                for literal in string_literals(&source) {
                    found.extend(literal.chars().filter(|c| !c.is_ascii()).map(|c| (c, format!("{}: {literal}", path.display()))));
                }
            }
        }
    }
    walk(&root.join("src"), &mut found);

    let font = egui::FontId::proportional(14.0);
    let mut missing: Vec<String> = Vec::new();
    for (c, origin) in found {
        // Espaços e controles (nbsp, tab…) não têm glyph próprio e não aparecem como caixinha.
        if c.is_whitespace() || c.is_control() {
            continue;
        }
        if !ctx.fonts_mut(|fonts| fonts.has_glyph(&font, c)) {
            missing.push(format!("{c} (U+{:04X}) em {origin}", u32::from(c)));
        }
    }
    missing.sort();
    missing.dedup();
    assert!(missing.is_empty(), "glyphs ausentes:\n{}", missing.join("\n"));
}

/// Os literais de texto de um arquivo-fonte, sem comentários (`//`) e sem os literais de caractere.
fn string_literals(source: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in source.lines() {
        let mut chars = line.chars().peekable();
        let mut current: Option<String> = None;
        while let Some(c) = chars.next() {
            match (&mut current, c) {
                (Some(text), '\\') => {
                    if let Some(next) = chars.next() {
                        text.push(next);
                    }
                }
                (Some(_), '"') => out.extend(current.take()),
                (Some(text), other) => text.push(other),
                (None, '"') => current = Some(String::new()),
                (None, '/') if chars.peek() == Some(&'/') => break,
                (None, '\'') => {
                    // Literal de caractere (`'"'`, `'\n'`) ou lifetime: pula até o fecho quando houver.
                    let rest: String = chars.clone().take(3).collect();
                    if rest.starts_with("\"'") {
                        chars.next();
                        chars.next();
                    }
                }
                _ => {}
            }
        }
    }
    out
}

/// As capturas de revisão: duas larguras (mínima e ~1100), nos dois temas, com a barra, as Configurações e a paleta.
#[test]
fn review_shots() {
    for (width, label) in [(NARROW, "340"), (1100.0, "1100")] {
        for (mode, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let mut harness = harness_sized(app("shots", Prefs::new("en", mode)), width);
            harness.run_steps(2);
            shot(&mut harness, &format!("bar-{name}-{label}"));
            click_bar(&mut harness, GEAR);
            harness.run_steps(4);
            shot(&mut harness, &format!("settings-{name}-{label}"));
            press(&mut harness, egui::Key::Escape, egui::Modifiers::NONE);
            click_bar(&mut harness, SEARCH);
            harness.run_steps(4);
            shot(&mut harness, &format!("palette-{name}-{label}"));
        }
    }
    // A tela principal com conteúdo e cada diálogo, nas duas larguras e nos dois temas.
    for (width, label) in [(NARROW, "340"), (1100.0, "1100")] {
        for (mode, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            for (what, setup) in tab_setups().into_iter().chain(dialog_setups()) {
                let mut app = loaded("shots-content", Prefs::new("en", mode));
                setup(&mut app);
                let mut harness = harness_sized(app, width);
                harness.run_steps(4);
                shot(&mut harness, &format!("{what}-{name}-{label}"));
            }
        }
    }
}

// ── The end of the Windows session ───────────────────────────────────────────────────────────────────────────

fn session(harness: &mut Harness<'_, UtilsApp>, phase: eframe::SessionEndPhase) {
    eframe::App::on_session_end(harness.state_mut(), &eframe::SessionEnding::new(phase));
}

fn type_in_the_scratchpad(harness: &mut Harness<'_, UtilsApp>, text: &str) {
    harness.get_by_role(Role::MultilineTextInput).focus();
    harness.run_steps(1);
    harness.input_mut().events.push(egui::Event::Text(text.into()));
    harness.run_steps(1);
}

/// Windows ends the process without closing the window: the note typed since the last autosave, which waits for
/// a pause in the typing, is written when the system says so, and again if it changed in between.
#[test]
fn the_end_of_the_session_writes_the_note_the_autosave_still_holds() {
    use eframe::SessionEndPhase::{Ending, Query};
    let mut app = app("session-end", Prefs::new("en", ThemeMode::Light));
    app.tab = Tab::Scratchpad;
    let mut harness = harness(app);
    harness.run_steps(2);
    type_in_the_scratchpad(&mut harness, "first");
    assert!(harness.state().notes.pending(), "the autosave has not run yet");
    let file = harness.state().config_file();
    session(&mut harness, Query);
    assert_eq!(crate::prefs::load_from(&file).notes, "first");
    assert!(!harness.state().notes.pending());

    type_in_the_scratchpad(&mut harness, " second");
    session(&mut harness, Ending);
    assert_eq!(crate::prefs::load_from(&file).notes, "first second");
}

/// With nothing waiting, no file is touched; and a session that goes on asks for nothing.
#[test]
fn the_end_of_the_session_writes_only_what_waits() {
    use eframe::SessionEndPhase::{Cancelled, Ending, Query};
    let mut app = app("session-end-idle", Prefs::new("en", ThemeMode::Light));
    app.tab = Tab::Scratchpad;
    let mut harness = harness(app);
    harness.run_steps(2);
    let file = harness.state().config_file();
    session(&mut harness, Query);
    session(&mut harness, Ending);
    assert!(!file.exists(), "nothing had changed");
    type_in_the_scratchpad(&mut harness, "later");
    session(&mut harness, Cancelled);
    assert!(!file.exists(), "the app goes on, and so does its autosave");
    assert!(harness.state().notes.pending());
}

/// A write that fails keeps the note waiting, for the next phase to try again.
#[test]
fn a_note_the_end_of_the_session_could_not_write_still_waits() {
    let mut app = app("session-end-fails", Prefs::new("en", ThemeMode::Light));
    app.tab = Tab::Scratchpad;
    // A folder in the place of the file.
    std::fs::create_dir_all(app.config_file()).expect("temp dir");
    let mut harness = harness(app);
    harness.run_steps(2);
    type_in_the_scratchpad(&mut harness, "kept");
    session(&mut harness, eframe::SessionEndPhase::Query);
    assert!(harness.state().notes.pending());
    std::fs::remove_dir(harness.state().config_file()).expect("temp dir");
    session(&mut harness, eframe::SessionEndPhase::Ending);
    assert_eq!(crate::prefs::load_from(&harness.state().config_file()).notes, "kept");
}

// ── What an update waits for ─────────────────────────────────────────────────────────────────────────────────

/// The updater closes the app without asking: it waits for each thing a close would lose, and for nothing else.
#[test]
fn an_update_waits_for_what_a_close_would_lose() {
    fn shot() -> crate::shot_editor::Shot {
        crate::shot_editor::Shot::new(image::RgbaImage::from_pixel(4, 4, image::Rgba([1, 2, 3, 255])))
    }
    let holds: Vec<(&str, Setup)> = vec![
        ("an entry being edited", |app| app.clip_ui.open_edit(1, "draft")),
        ("a new alarm", |app| app.tools.open_alarm()),
        ("a running timer", |app| app.tools.start_timer()),
        ("changed settings", |app| {
            app.open_settings();
            app.options.draft_alarm_sound("C:/sounds/bell.wav");
        }),
        ("the selection of a capture", |app| app.capture.pretend_open()),
        ("an open file dialog", |app| app.pickers.pretend_open()),
        ("a capture never saved", |app| app.shot = Some(shot())),
        ("an image waiting to be converted", |app| app.convert.enqueue([png("holds")])),
        ("an entry about to be pasted", |app| app.popup_paste = Some(1)),
    ];
    for (what, set) in holds {
        let mut app = app("holds", Prefs::new("en", ThemeMode::Light));
        assert!(!app.holds_unsaved_work(), "a fresh app holds nothing");
        set(&mut app);
        assert!(app.holds_unsaved_work(), "{what}");
    }

    let free: Vec<(&str, Setup)> = vec![
        ("settings only opened", |app| app.open_settings()),
        ("a QR code", |app| app.clip_ui.open_qr("text")),
        ("the text of an image, read again at will", |app| app.clip_ui.show_ocr(1, "text".into())),
        ("the question of Clear", |app| app.clip_ui.open_clear()),
        ("a file the converter can't take", |app| app.convert.enqueue([PathBuf::from("notes.txt")])),
    ];
    for (what, set) in free {
        let mut app = app("free", Prefs::new("en", ThemeMode::Light));
        set(&mut app);
        assert!(!app.holds_unsaved_work(), "{what}");
    }
}

/// Settings closed without saving are given up, and hold nothing.
#[test]
fn settings_that_were_closed_hold_nothing() {
    let mut app = app("closed-settings", Prefs::new("en", ThemeMode::Light));
    app.open_settings();
    app.options.draft_alarm_sound("C:/sounds/bell.wav");
    let mut harness = harness(app);
    harness.run_steps(2);
    assert!(harness.state().holds_unsaved_work());
    press(&mut harness, egui::Key::Escape, egui::Modifiers::NONE);
    assert!(!harness.state().options.is_open());
    assert!(!harness.state().holds_unsaved_work());
}

/// A small PNG in a folder of the test.
fn png(name: &str) -> PathBuf {
    let dir = scratch(name);
    std::fs::create_dir_all(&dir).expect("temp dir");
    let path = dir.join("image.png");
    image::RgbaImage::from_pixel(8, 8, image::Rgba([200, 60, 60, 255])).save(&path).expect("png");
    path
}

// ── The scratchpad on its way to the disk ────────────────────────────────────────────────────────────────────

/// An app on the scratchpad with `text` typed and not saved yet.
fn typed(name: &str, text: &str) -> Harness<'static, UtilsApp> {
    let mut app = app(name, Prefs::new("en", ThemeMode::Light));
    app.tab = Tab::Scratchpad;
    let mut harness = harness(app);
    harness.run_steps(2);
    type_in_the_scratchpad(&mut harness, text);
    assert!(harness.state().notes.pending());
    harness
}

/// An autosave that fails says so, keeps the note waiting and tries again after another pause, not at each frame.
#[test]
fn an_autosave_that_fails_says_so_and_tries_again() {
    let mut harness = typed("autosave-fails", "kept");
    let file = harness.state().config_file();
    std::fs::create_dir_all(&file).expect("temp dir");
    harness.state_mut().notes.make_due();
    harness.run_steps(1);
    let app = harness.state();
    assert!(app.status.starts_with('⚠'), "the footer says {:?}", app.status);
    assert!(app.notes.pending(), "the note was given up");
    assert!(!app.notes.due(crate::history::now_ms()), "it would try at each frame");

    std::fs::remove_dir(&file).expect("temp dir");
    harness.state_mut().notes.make_due();
    harness.run_steps(1);
    assert_eq!(harness.state().status, "saved");
    assert!(!harness.state().notes.pending());
    assert_eq!(crate::prefs::load_from(&file).notes, "kept");
}

/// "Exit" writes the note typed in the last second.
#[test]
fn exit_writes_the_note_the_autosave_still_holds() {
    let mut harness = typed("exit-note", "last words");
    harness.state_mut().quit = true;
    harness.run_steps(1);
    assert_eq!(crate::prefs::load_from(&harness.state().config_file()).notes, "last words");
}

/// One turn of the update card, with `answer` in the place of the real card's. Returns what the card was told
/// about closing the app, and whether the window was asked to close.
fn update_step(app: &mut UtilsApp, answer: Action) -> (bool, bool) {
    let ctx = egui::Context::default();
    let mut answer = Some(answer);
    let mut told = None;
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        if let Some(answer) = answer.take() {
            app.update_step(ui.ctx(), |_, _, can_close| {
                told = Some(can_close);
                answer
            });
        }
    });
    // Nothing paints here.
    output.textures_delta.clear();
    let asked = output.viewport_output.values().any(|view| view.commands.contains(&egui::ViewportCommand::Close));
    #[cfg(windows)]
    assert_eq!(app.allow_close, asked, "a close that only hides the window, or an X that closes the app");
    (told.expect("the card was asked"), asked)
}

/// The card hears that the app can't close while something would be lost, and only `Close` closes it.
#[test]
fn the_update_card_knows_whether_the_app_can_close() {
    let mut app = app("update-card", Prefs::new("en", ThemeMode::Light));
    assert_eq!(update_step(&mut app, Action::None), (true, false));
    app.popup_paste = Some(1);
    assert_eq!(update_step(&mut app, Action::None), (false, false));
    app.popup_paste = None;
    assert_eq!(update_step(&mut app, Action::Close), (true, true));
}

/// The close of an update writes the note typed in the last second.
#[test]
fn the_close_of_an_update_writes_the_note() {
    let mut harness = typed("update-note", "last words");
    assert_eq!(update_step(harness.state_mut(), Action::Close), (true, true));
    assert_eq!(crate::prefs::load_from(&harness.state().config_file()).notes, "last words");
    assert!(!harness.state().notes.pending());
}

/// When the note can't be written, the update doesn't close the app: the note is only in it.
#[test]
fn an_update_does_not_close_over_a_note_it_could_not_write() {
    let mut harness = typed("update-note-fails", "kept");
    let file = harness.state().config_file();
    std::fs::create_dir_all(&file).expect("temp dir");
    assert_eq!(update_step(harness.state_mut(), Action::Close), (true, false));
    let app = harness.state();
    assert!(app.notes.pending());
    assert!(app.status.starts_with('⚠'), "the footer says {:?}", app.status);
}

/// Without a tray, the window's X closes the app, and goes through no Exit: the note is written on the way out. A
/// close that wrote it already writes nothing more.
#[test]
fn closing_the_window_writes_the_note_the_autosave_still_holds() {
    let mut harness = typed("close-note", "last words");
    let file = harness.state().config_file();
    eframe::App::on_exit(harness.state_mut());
    assert_eq!(crate::prefs::load_from(&file).notes, "last words");
    std::fs::remove_file(&file).expect("the file is there");
    eframe::App::on_exit(harness.state_mut());
    assert!(!file.exists(), "nothing was waiting");
}
