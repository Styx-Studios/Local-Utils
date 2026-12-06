//! Tema do Local Utils: o modo da suíte (`craft_icons::ThemeMode` — Automático, Claro, Escuro) + `Tokens` (as
//! cores da identidade do app) aplicados por `set_visuals_of` nos DOIS temas; no Automático o egui troca sozinho
//! quando o SO muda. Widgets nunca hard-codam cor: leem `ui.visuals()` (o `Skin` do app) ou os Tokens.

use craft_icons::ThemeMode;
use egui::Color32;

/// A preferência do egui de um modo: o Automático continua automático (não resolve para fixo).
fn preference(mode: ThemeMode) -> egui::ThemePreference {
    match mode {
        ThemeMode::Light => egui::ThemePreference::Light,
        ThemeMode::Dark => egui::ThemePreference::Dark,
        ThemeMode::System => egui::ThemePreference::System,
    }
}

/// As cores do Local Utils: os cinzas neutros da suíte (os do Local PDF) e a cor do app como destaque;
/// widgets nunca hard-codam cor.
#[derive(Clone, Copy, Debug)]
pub struct Tokens {
    pub dark: bool,
    /// Fundo de painel/janela.
    pub base: Color32,
    /// Fundo "afundado": campos, cards, gráficos.
    pub input: Color32,
    /// Bordas sutis e fortes.
    pub border: Color32,
    pub border_strong: Color32,
    /// Texto principal.
    pub text: Color32,
    /// Texto secundário (legendas, rótulos pequenos), opaco: lido sobre a base, o cartão, o card elevado, o
    /// hover e o item selecionado. `Skin.muted` e `.weak()` leem este token.
    pub muted: Color32,
    /// Hover/pressionado sobre superfícies.
    pub hover: Color32,
    pub pressed: Color32,
    /// Destaque de PREENCHIMENTO (pill, barra, contorno de foco, links), com `on_accent` por cima.
    pub accent: Color32,
    /// O accent como TINTA (rótulo selecionado, badge, estrela, valor em destaque) sobre as superfícies.
    pub accent_text: Color32,
    /// Sombras.
    pub shadow: Color32,
}

impl Tokens {
    pub fn light() -> Self {
        Tokens {
            dark: false,
            base: Color32::from_rgb(0xf1, 0xf1, 0xf3),
            input: Color32::from_rgb(0xff, 0xff, 0xff),
            border: Color32::from_black_alpha(25),
            border_strong: Color32::from_black_alpha(55),
            text: Color32::from_rgb(0x22, 0x22, 0x26),
            muted: Color32::from_rgb(0x55, 0x55, 0x5d),
            hover: Color32::from_black_alpha(14),
            pressed: Color32::from_black_alpha(28),
            accent: Color32::from_rgb(0x2f, 0x62, 0xb8),
            accent_text: Color32::from_rgb(0x13, 0x50, 0xb8),
            shadow: Color32::from_black_alpha(45),
        }
    }

    pub fn dark() -> Self {
        Tokens {
            dark: true,
            base: Color32::from_rgb(0x26, 0x26, 0x2a),
            input: Color32::from_rgb(0x19, 0x19, 0x1c),
            border: Color32::from_white_alpha(30),
            border_strong: Color32::from_white_alpha(65),
            text: Color32::from_rgb(0xec, 0xec, 0xef),
            muted: Color32::from_rgb(0xb4, 0xb4, 0xbc),
            hover: Color32::from_white_alpha(16),
            pressed: Color32::from_white_alpha(30),
            accent: Color32::from_rgb(0x6e, 0x9b, 0xf0),
            accent_text: Color32::from_rgb(0x8c, 0xb6, 0xfa),
            shadow: Color32::from_black_alpha(140),
        }
    }
}

/// Opacidade do lavado do accent (a mesma dos apps irmãos): clara o bastante para a tinta `accent_text` e o
/// `muted` passarem de 4,5:1 por cima, na base e no cartão, nos dois temas.
const SELECTION_ALPHA: f32 = 0.15;

/// Fundo do item selecionado (`selection.bg_fill`) e da linha em foco das listas: o accent lavado. Uma receita
/// só para os dois.
pub fn selection_wash(accent: Color32) -> Color32 {
    accent.gamma_multiply(SELECTION_ALPHA)
}

/// Aplica AMBOS os temas (`set_visuals_of` Light e Dark) + o modo. No Automático o egui alterna sozinho quando
/// o SO muda.
pub fn apply(ctx: &egui::Context, mode: ThemeMode) {
    ctx.set_visuals_of(egui::Theme::Light, visuals(&Tokens::light()));
    ctx.set_visuals_of(egui::Theme::Dark, visuals(&Tokens::dark()));
    ctx.all_styles_mut(|s| {
        s.spacing.item_spacing = egui::vec2(6.0, 4.0);
        s.spacing.button_padding = egui::vec2(8.0, 3.0);
        s.spacing.interact_size = egui::vec2(24.0, 22.0);
        s.spacing.menu_margin = egui::Margin::same(6);
    });
    ctx.options_mut(|o| {
        o.fallback_theme = egui::Theme::Dark;
        o.theme_preference = preference(mode);
    });
}

/// Visuals de um tema a partir dos Tokens (molde do local-office).
fn visuals(t: &Tokens) -> egui::Visuals {
    let mut v = if t.dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    v.panel_fill = t.base;
    v.window_fill = t.input;
    v.extreme_bg_color = t.input;
    v.faint_bg_color = t.base;
    v.code_bg_color = t.input;
    v.window_stroke = egui::Stroke::new(1.0, t.border_strong);
    v.window_corner_radius = egui::CornerRadius::same(8);
    v.menu_corner_radius = egui::CornerRadius::same(6);
    v.selection.bg_fill = selection_wash(t.accent);
    v.selection.stroke = egui::Stroke::new(1.0, t.accent_text);
    v.hyperlink_color = t.accent;
    // Todo `.weak()` e o `Skin.muted` saem do token opaco, medido contra cada fundo: nunca um `text × 0,6`.
    v.weak_text_color = Some(t.muted);
    v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, t.border);
    v.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, t.text);
    v.widgets.inactive.bg_fill = t.input;
    v.widgets.inactive.weak_bg_fill = t.input;
    v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, t.border);
    v.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, t.text);
    v.widgets.inactive.corner_radius = egui::CornerRadius::same(4);
    v.widgets.hovered.bg_fill = t.hover;
    v.widgets.hovered.weak_bg_fill = t.hover;
    v.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, t.border_strong);
    v.widgets.hovered.fg_stroke = egui::Stroke::new(1.0, t.text);
    v.widgets.hovered.corner_radius = egui::CornerRadius::same(4);
    v.widgets.active.bg_fill = t.pressed;
    v.widgets.active.weak_bg_fill = t.pressed;
    v.widgets.active.fg_stroke = egui::Stroke::new(1.0, t.text);
    v.widgets.active.corner_radius = egui::CornerRadius::same(4);
    v.widgets.open.bg_fill = t.pressed;
    v.widgets.open.weak_bg_fill = t.pressed;
    v.popup_shadow = egui::Shadow { offset: [0, 4], blur: 16, spread: 0, color: t.shadow };
    v.window_shadow = egui::Shadow { offset: [0, 8], blur: 28, spread: 0, color: t.shadow };
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_mode_maps_to_its_egui_preference() {
        assert_eq!(preference(ThemeMode::System), egui::ThemePreference::System);
        assert_eq!(preference(ThemeMode::Light), egui::ThemePreference::Light);
        assert_eq!(preference(ThemeMode::Dark), egui::ThemePreference::Dark);
    }

    /// Contraste WCAG entre duas cores opacas.
    fn contrast(a: Color32, b: Color32) -> f32 {
        fn luminance(c: Color32) -> f32 {
            let channel = |v: u8| {
                let v = f32::from(v) / 255.0;
                if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
            };
            0.2126 * channel(c.r()) + 0.7152 * channel(c.g()) + 0.0722 * channel(c.b())
        }
        let (hi, lo) = (luminance(a).max(luminance(b)), luminance(a).min(luminance(b)));
        (hi + 0.05) / (lo + 0.05)
    }

    /// O texto do pill primário (sobre o accent CHEIO) e o accent como link/ícone sobre o fundo passam de 4,5:1
    /// (AA) nos dois temas.
    #[test]
    fn the_accent_is_readable_in_both_themes() {
        for tokens in [Tokens::light(), Tokens::dark()] {
            let skin = crate::ui::Skin::from_visuals(&visuals(&tokens));
            assert_eq!(skin.accent, tokens.accent, "o Skin usa o accent cheio");
            let on_pill = contrast(skin.accent, skin.on_accent);
            let on_base = contrast(skin.accent, tokens.base);
            assert!(on_pill >= 4.5, "dark={}: texto sobre o accent {on_pill:.2}:1", tokens.dark);
            assert!(on_base >= 4.5, "dark={}: accent sobre o fundo {on_base:.2}:1", tokens.dark);
        }
    }

    /// Compõe uma cor (possivelmente translúcida) sobre um fundo como o egui desenha: os canais do `Color32`
    /// já vêm pré-multiplicados, então o resultado é `fg + bg × (1 − alfa)`, em gama.
    fn over(fg: Color32, bg: Color32) -> Color32 {
        let alfa = f32::from(fg.a()) / 255.0;
        let canal = |s: u8, d: u8| (f32::from(s) + f32::from(d) * (1.0 - alfa)).round().clamp(0.0, 255.0) as u8;
        Color32::from_rgb(canal(fg.r(), bg.r()), canal(fg.g(), bg.g()), canal(fg.b(), bg.b()))
    }

    /// Todo texto do app (principal, `muted`, `.weak()`, o accent como tinta e a estrela vazia) lê com >= 4,5:1
    /// (WCAG AA) sobre cada superfície em que é desenhado, nos dois temas: base, cartão, card elevado, o hover
    /// (da `Skin` e dos widgets do egui) e o `active` sobre cada uma, o chip dos badges, o item selecionado
    /// (`selection.bg_fill`) e a linha em foco das listas (e o hover por cima dela). As cores vêm do código
    /// real (`visuals`, `Skin::from_visuals`, `selection_wash`, `focus_wash`), nunca de cópias dos números.
    #[test]
    fn every_text_token_reads_on_the_surfaces_it_is_drawn_on() {
        let mut falhas = Vec::new();
        for tokens in [Tokens::light(), Tokens::dark()] {
            let tema = if tokens.dark { "escuro" } else { "claro" };
            let v = visuals(&tokens);
            let skin = crate::ui::Skin::from_visuals(&v);
            let planos = [("base", v.panel_fill), ("cartão", skin.card), ("card elevado", skin.elevated)];
            let weak = v.weak_text_color();
            let estrela = skin.text.gamma_multiply(0.75);
            let mut pares: Vec<(String, Color32, Color32)> = Vec::new();
            let mut tintas = |nome: &str, fundo: Color32, com_selecao: bool| {
                let mut lista = vec![
                    ("texto", skin.text),
                    ("muted", skin.muted),
                    (".weak()", weak),
                    ("accent_text", skin.accent_text),
                    ("estrela vazia", estrela),
                ];
                if com_selecao {
                    lista.push(("selection.stroke", v.selection.stroke.color));
                }
                for (tinta, cor) in lista {
                    pares.push((format!("{tinta}/{nome}"), over(cor, fundo), fundo));
                }
            };
            for (nome, plano) in planos {
                tintas(nome, plano, false);
                tintas(&format!("hover da Skin sobre {nome}"), over(skin.hover, plano), false);
                tintas(&format!("hover do egui sobre {nome}"), over(v.widgets.hovered.bg_fill, plano), false);
                // O `active` (botão pressionado) só ocorre sobre a base e o cartão; a linha em foco, só nas
                // listas (base) e no popup (cartão).
                let lista_ou_popup = nome != "card elevado";
                if lista_ou_popup {
                    tintas(&format!("active sobre {nome}"), over(v.widgets.active.bg_fill, plano), false);
                }
                tintas(&format!("chip dentro de {nome}"), over(skin.hover, plano), false);
                let selecao = over(v.selection.bg_fill, plano);
                tintas(&format!("seleção sobre {nome}"), selecao, true);
                if lista_ou_popup {
                    let foco = over(selection_wash(skin.accent), plano);
                    tintas(&format!("linha em foco sobre {nome}"), foco, false);
                    tintas(&format!("linha em foco com hover sobre {nome}"), over(skin.hover, foco), false);
                }
            }
            for (par, fg, bg) in pares {
                let ratio = contrast(fg, bg);
                if ratio < 4.5 {
                    falhas.push(format!("{par} no tema {tema}: {ratio:.2}:1"));
                }
            }
        }
        assert!(falhas.is_empty(), "texto abaixo de 4,5:1 (WCAG AA):\n{}", falhas.join("\n"));
    }
}
