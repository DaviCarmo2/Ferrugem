// SPDX-License-Identifier: LGPL-3.0-only
// Origem: GregTech CEu Modern, https://github.com/GregTechCEu/GregTech-Modern
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! O que as telas das maquinas tem em comum: medidores, com o numero na dica, e a dica dos itens.

use mod_api::{ClientHost, DrawContext, ItemPart, Registrar, Screen, Text, TooltipEvent};

pub const WATER: u32 = 0xFF2F_5FD0;
pub const STEAM: u32 = 0xFFC9_D3DB;
pub const HEAT: u32 = 0xFFD9_5B1F;
pub const ENERGY: u32 = 0xFFE3_B72B;
pub const WORK: u32 = 0xFF2E_9E3A;
pub const WARNING: u32 = 0xFF7A_0C0C;
const FRAME: u32 = 0xFF37_3737;
const HOLLOW: u32 = 0xFF6B_6B6B;

pub const SIZE: [f32; 2] = [176.0, 166.0];
pub const INVENTORY_AT: [f32; 2] = [8.0, 84.0];

/// Tela do tamanho comum do jogo, com o titulo e o inventario nos lugares de sempre. Um espaco sem
/// lugar fica escondido.
pub fn screen(slots: &[Option<[f32; 2]>]) -> Screen {
    Screen {
        width: SIZE[0],
        height: SIZE[1],
        slots: slots.to_vec(),
        inventory_x: INVENTORY_AT[0],
        inventory_y: INVENTORY_AT[1],
        ..Screen::default()
    }
}

/// A mesma tela, para a maquina que escreve o proprio titulo com [`labels`].
pub fn labelled(slots: &[Option<[f32; 2]>]) -> Screen {
    Screen { own_labels: true, ..screen(slots) }
}

/// A cor e os lugares dos dois nomes em toda tela do jogo.
const INK: u32 = 0xFF40_4040;
const TITLE_AT: [f32; 2] = [8.0, 6.0];
const INVENTORY_Y: f32 = 72.0;

/// O pedaco do nome que diz a tensao: baixa e media.
pub const TIERS: [&str; 2] = ["frg.machine.tier", "frg.machine.medium_tier"];

/// O nome da maquina e o do inventario. Em portugues alguns passam da borda com a tensao no fim:
/// esses a perdem na tela, e o item continua a dize-la.
pub fn labels(host: &dyn ClientHost, draw: &mut dyn DrawContext, origin: [f32; 2], block: &str) {
    let mut title = line(host, &format!("block.frg.{block}"), &[]);
    if draw.text_width(&title) > SIZE[0] - 2.0 * TITLE_AT[0] {
        title = TIERS.iter().fold(title, |title, tier| title.replace(&line(host, tier, &[]), ""));
    }
    let left = origin[0] + TITLE_AT[0];
    draw.text(&title, [left, origin[1] + TITLE_AT[1]], INK, false);
    let inventory = line(host, "container.inventory", &[]);
    draw.text(&inventory, [left, origin[1] + INVENTORY_Y], INK, false);
}

/// Uma barra que enche de baixo para cima, ou da esquerda para a direita quando e mais larga do
/// que alta.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gauge {
    pub at: [f32; 2],
    pub size: [f32; 2],
    pub color: u32,
}

impl Gauge {
    pub fn holds(&self, [x, y]: [f32; 2]) -> bool {
        let ([left, top], [width, height]) = (self.at, self.size);
        (left..left + width).contains(&x) && (top..top + height).contains(&y)
    }

    #[cfg(test)]
    pub fn bounds(&self) -> [f32; 4] {
        [self.at[0], self.at[1], self.size[0], self.size[1]]
    }

    /// A parte cheia, em relacao ao canto da tela, dentro da moldura de um pixel.
    fn filled(&self, value: i32, full: i32) -> [f32; 4] {
        let ([left, top], [width, height]) = (self.at, self.size);
        let (width, height) = (width - 2.0, height - 2.0);
        let share = (value.clamp(0, full.max(0)) as f32) / (full.max(1) as f32);
        if width > height {
            return [left + 1.0, top + 1.0, (width * share).ceil(), height];
        }
        let level = (height * share).ceil();
        [left + 1.0, top + 1.0 + height - level, width, level]
    }

    pub fn draw(&self, draw: &mut dyn DrawContext, origin: [f32; 2], value: i32, full: i32) {
        let at = |[x, y, width, height]: [f32; 4]| [origin[0] + x, origin[1] + y, width, height];
        let ([left, top], [width, height]) = (self.at, self.size);
        draw.fill(at([left, top, width, height]), FRAME);
        draw.fill(at([left + 1.0, top + 1.0, width - 2.0, height - 2.0]), HOLLOW);
        if value > 0 {
            draw.fill(at(self.filled(value, full)), self.color);
        }
    }
}

/// O texto `key` traduzido, com cada `%s` trocado na ordem.
pub fn line(host: &dyn ClientHost, key: &str, values: &[i32]) -> String {
    let text = host.translate(key).unwrap_or_else(|| key.into());
    values.iter().fold(text, |text, value| text.replacen("%s", &value.to_string(), 1))
}

/// Escreve `text` no meio da tela, na altura `y`.
pub fn centered(draw: &mut dyn DrawContext, origin: [f32; 2], text: &str, y: f32, color: u32) {
    let left = ((SIZE[0] - draw.text_width(text)) / 2.0).floor();
    draw.text(text, [origin[0] + left, origin[1] + y], color, false);
}

/// Altura de uma linha de [`paragraph`].
pub const LINE: f32 = 10.0;

/// Escreve `text` a partir de `at`, em linhas de ate `width`.
pub fn paragraph(
    draw: &mut dyn DrawContext,
    origin: [f32; 2],
    text: &str,
    at: [f32; 2],
    width: f32,
    color: u32,
) {
    let mut lines = vec![String::new()];
    for word in text.split(' ') {
        let last = lines.last_mut().expect("comeca com uma linha");
        let longer = if last.is_empty() { word.into() } else { format!("{last} {word}") };
        if last.is_empty() || draw.text_width(&longer) <= width {
            *last = longer;
        } else {
            lines.push(word.into());
        }
    }
    for (index, text) in lines.iter().enumerate() {
        let y = origin[1] + at[1] + LINE * index as f32;
        draw.text(text, [origin[0] + at[0], y], color, false);
    }
}

/// Cinza da dica, em ABGR, como a API pede.
const GRAY: u32 = 0xFFAA_AAAA;

/// Mostra na dica do item `item` as linhas de `facts`, cada uma com seus numeros.
pub fn describe(registrar: &mut dyn Registrar, item: &str, facts: Vec<(&'static str, Vec<i32>)>) {
    let key = registrar.item_key(item);
    registrar.item_part(key, Facts(facts));
}

struct Facts(Vec<(&'static str, Vec<i32>)>);

#[mod_api::horizon_part]
impl ItemPart for Facts {
    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        event.lines.extend(self.0.iter().map(|(key, values)| {
            let values = values.iter().map(|value| Text::literal(value.to_string())).collect();
            (Text::translate(*key, values), GRAY)
        }));
    }
}

/// Confere que nada em uma tela se sobrepoe e que tudo cabe nela.
#[cfg(test)]
pub fn assert_apart(slots: &[[f32; 2]], others: &[[f32; 4]]) {
    let mut boxes: Vec<[f32; 4]> =
        slots.iter().map(|[x, y]| [x - 1.0, y - 1.0, 18.0, 18.0]).chain(others.to_vec()).collect();
    // Titulo, nome do inventario e o proprio inventario.
    boxes.extend([[8.0, 6.0, 160.0, 9.0], [8.0, 72.0, 160.0, 9.0]]);
    boxes.push([INVENTORY_AT[0] - 1.0, INVENTORY_AT[1] - 1.0, 162.0, 76.0]);
    for (index, a) in boxes.iter().enumerate() {
        let fits = a[0] >= 0.0 && a[1] >= 0.0 && a[0] + a[2] <= SIZE[0] && a[1] + a[3] <= SIZE[1];
        assert!(fits, "{a:?} fora da tela");
        for b in &boxes[index + 1..] {
            let apart = a[0] + a[2] <= b[0]
                || b[0] + b[2] <= a[0]
                || a[1] + a[3] <= b[1]
                || b[1] + b[3] <= a[1];
            assert!(apart, "{a:?} sobre {b:?}");
        }
    }
}

/// Quanto um texto ocupa com as letras do jogo, com o pixel que separa uma da outra.
#[cfg(test)]
pub fn width(text: &str) -> usize {
    let letter = |letter: char| match letter {
        'i' | '.' | ',' | '·' => 2,
        'l' | 'í' => 3,
        't' | 'I' | ' ' => 4,
        'f' | 'k' => 5,
        _ => 6,
    };
    text.chars().map(letter).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gauge_fills_from_the_bottom_or_from_the_left() {
        let tall = Gauge { at: [10.0, 10.0], size: [12.0, 52.0], color: WATER };
        assert_eq!(tall.filled(50, 100), [11.0, 36.0, 10.0, 25.0]);
        assert_eq!(tall.filled(100, 100), [11.0, 11.0, 10.0, 50.0]);
        assert_eq!(tall.filled(500, 100), tall.filled(100, 100));
        // Um pouco ja aparece.
        assert_eq!(tall.filled(1, 16_000)[3], 1.0);
        let wide = Gauge { size: [42.0, 8.0], ..tall };
        assert_eq!(wide.filled(1, 2), [11.0, 11.0, 20.0, 6.0]);
        assert_eq!(wide.filled(3, 0)[2], 0.0);
    }

    #[test]
    fn the_pointer_is_over_the_gauge_only_inside_it() {
        let gauge = Gauge { at: [10.0, 10.0], size: [12.0, 52.0], color: WATER };
        assert!(gauge.holds([10.0, 10.0]) && gauge.holds([21.9, 61.9]));
        assert!(!gauge.holds([22.0, 30.0]) && !gauge.holds([15.0, 62.0]));
    }
}
