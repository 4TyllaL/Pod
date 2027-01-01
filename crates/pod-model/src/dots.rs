//! Matrizes de pontos do tema "Pontos": numerais, letras, ícones, trilhas e anéis. Puro: aqui só se
//! decide quais pontos acendem; tamanho e cor são do renderer. Os desenhos são próprios do Pod (não
//! vêm de nenhuma fonte), numa grade de 5×7 com acentos acima da caixa.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dot {
    /// Sem ponto.
    Off,
    /// Ponto apagado da trilha.
    Dim,
    /// Ponto aceso na cor do papel pedido.
    On,
    /// Ponto aceso na cor de destaque.
    Accent,
}

pub const MAX_CELLS: usize = 1024;
/// Altura das letras e numerais, em pontos.
pub const GLYPH_ROWS: usize = 7;
/// Linhas reservadas acima da letra quando há acento.
const ACCENT_ROWS: usize = 2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DotGrid {
    pub cols: usize,
    pub rows: usize,
    /// Linha a linha, `cols * rows` células.
    pub cells: Vec<Dot>,
}

impl DotGrid {
    fn blank(cols: usize, rows: usize) -> Self {
        Self { cols, rows, cells: vec![Dot::Off; cols * rows] }
    }

    fn set(&mut self, x: usize, y: usize, d: Dot) {
        if x < self.cols && y < self.rows {
            self.cells[y * self.cols + x] = d;
        }
    }

    pub fn get(&self, x: usize, y: usize) -> Dot {
        self.cells[y * self.cols + x]
    }

    pub fn is_valid(&self) -> bool {
        self.cells.len() == self.cols * self.rows && self.cells.len() <= MAX_CELLS
    }

    /// Lado do passo entre pontos: `want`, ou menos se a matriz não coubesse em `max_w`.
    pub fn fit(&self, want: f32, max_w: f32) -> f32 {
        want.min(max_w / self.cols.max(1) as f32)
    }

    fn parse(art: &str) -> Self {
        let lines: Vec<&str> = art.split('/').collect();
        let cols = lines.iter().map(|l| l.len()).max().unwrap_or(0);
        let mut g = Self::blank(cols, lines.len());
        for (y, l) in lines.iter().enumerate() {
            for (x, c) in l.bytes().enumerate() {
                match c {
                    b'#' => g.set(x, y, Dot::On),
                    b'*' => g.set(x, y, Dot::Accent),
                    _ => {}
                }
            }
        }
        g
    }
}

/// Desenho de um caractere (maiúsculas sem acento).
fn glyph(c: char) -> Option<&'static str> {
    Some(match c {
        '0' => ".###./#...#/#...#/#...#/#...#/#...#/.###.",
        '1' => ".#./##./.#./.#./.#./.#./###",
        '2' => ".###./#...#/....#/..##./.#.../#..../#####",
        '3' => ".###./#...#/....#/..##./....#/#...#/.###.",
        '4' => "...#./..##./.#.#./#..#./#####/...#./...#.",
        '5' => "#####/#..../####./....#/....#/#...#/.###.",
        '6' => ".###./#..../#..../####./#...#/#...#/.###.",
        '7' => "#####/....#/...#./..#../..#../.#.../.#...",
        '8' => ".###./#...#/#...#/.###./#...#/#...#/.###.",
        '9' => ".###./#...#/#...#/.####/....#/....#/.###.",
        'A' => ".###./#...#/#...#/#####/#...#/#...#/#...#",
        'B' => "####./#...#/#...#/####./#...#/#...#/####.",
        'C' => ".###./#...#/#..../#..../#..../#...#/.###.",
        'D' => "####./#...#/#...#/#...#/#...#/#...#/####.",
        'E' => "#####/#..../#..../####./#..../#..../#####",
        'F' => "#####/#..../#..../####./#..../#..../#....",
        'G' => ".###./#...#/#..../#.###/#...#/#...#/.###.",
        'H' => "#...#/#...#/#...#/#####/#...#/#...#/#...#",
        'I' => "###/.#./.#./.#./.#./.#./###",
        'J' => "..###/...#./...#./...#./...#./#..#./.##..",
        'K' => "#...#/#..#./#.#../##.../#.#../#..#./#...#",
        'L' => "#..../#..../#..../#..../#..../#..../#####",
        'M' => "#...#/##.##/#.#.#/#.#.#/#...#/#...#/#...#",
        'N' => "#...#/##..#/#.#.#/#..##/#...#/#...#/#...#",
        'O' => ".###./#...#/#...#/#...#/#...#/#...#/.###.",
        'P' => "####./#...#/#...#/####./#..../#..../#....",
        'Q' => ".###./#...#/#...#/#...#/#.#.#/#..#./.##.#",
        'R' => "####./#...#/#...#/####./#.#../#..#./#...#",
        'S' => ".####/#..../#..../.###./....#/....#/####.",
        'T' => "#####/..#../..#../..#../..#../..#../..#..",
        'U' => "#...#/#...#/#...#/#...#/#...#/#...#/.###.",
        'V' => "#...#/#...#/#...#/#...#/#...#/.#.#./..#..",
        'W' => "#...#/#...#/#...#/#.#.#/#.#.#/##.##/#...#",
        'X' => "#...#/#...#/.#.#./..#../.#.#./#...#/#...#",
        'Y' => "#...#/#...#/.#.#./..#../..#../..#../..#..",
        'Z' => "#####/....#/...#./..#../.#.../#..../#####",
        ':' => "././#/./#/./.",
        ',' => "../../../../../.#/#.",
        '.' => "././././././#",
        '\u{b0}' => "###/#.#/###/.../.../.../...",
        '\u{2212}' | '-' | '\u{2014}' => ".../.../.../###/.../.../...",
        '+' => "...../..#../..#../#####/..#../..#../.....",
        '/' => "..#/..#/.#./.#./.#./#../#..",
        '%' => "##..#/##..#/...#./..#../.#.../#..##/#..##",
        ' ' => "../../../../../../..",
        _ => return None,
    })
}

/// Separa a letra do acento (só o que o português usa em maiúsculas).
fn unaccent(c: char) -> (char, Option<&'static str>) {
    const ACUTE: &str = "...#./..#..";
    const CIRC: &str = "..#../.#.#.";
    const TILDE: &str = ".#.#./#.#..";
    match c {
        '\u{c1}' => ('A', Some(ACUTE)),
        '\u{c9}' => ('E', Some(ACUTE)),
        '\u{d3}' => ('O', Some(ACUTE)),
        '\u{da}' => ('U', Some(ACUTE)),
        '\u{c2}' => ('A', Some(CIRC)),
        '\u{ca}' => ('E', Some(CIRC)),
        '\u{d4}' => ('O', Some(CIRC)),
        '\u{c3}' => ('A', Some(TILDE)),
        '\u{d5}' => ('O', Some(TILDE)),
        other => (other, None),
    }
}

/// Texto em pontos (maiúsculas). Um caractere sem desenho vira espaço: nunca quebra o cartão. Com
/// acento a matriz ganha linhas no topo.
pub fn text(s: &str) -> DotGrid {
    let up: Vec<char> = s.chars().flat_map(char::to_uppercase).collect();
    let parts: Vec<(DotGrid, Option<&str>)> = up
        .iter()
        .map(|&c| {
            let (base, accent) = unaccent(c);
            (DotGrid::parse(glyph(base).or_else(|| glyph(' ')).unwrap_or("")), accent)
        })
        .collect();
    let top = if parts.iter().any(|(_, a)| a.is_some()) { ACCENT_ROWS } else { 0 };
    let cols = (parts.iter().map(|(g, _)| g.cols + 1).sum::<usize>()).saturating_sub(1);
    let mut out = DotGrid::blank(cols, GLYPH_ROWS + top);
    let mut x0 = 0;
    for (g, accent) in &parts {
        let mut stamp = |src: &DotGrid, dy: usize| {
            for y in 0..src.rows {
                for x in 0..src.cols {
                    if src.get(x, y) != Dot::Off {
                        out.set(x0 + x, y + dy, src.get(x, y));
                    }
                }
            }
        };
        stamp(g, top);
        if let Some(a) = accent {
            stamp(&DotGrid::parse(a), 0);
        }
        x0 += g.cols + 1;
    }
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Sun,
    Moon,
    PartlyCloudy,
    Cloud,
    Rain,
    Snow,
    Storm,
    Drop,
    Bolt,
    Plug,
    Note,
    Check,
}

pub fn icon(i: Icon) -> DotGrid {
    DotGrid::parse(match i {
        Icon::Sun => "......*....../.*.........*./....*****..../...*******.../...*******.../*..*******..*/...*******.../...*******.../....*****..../.*.........*./......*......",
        Icon::Moon => "....###..../..###....../.###......./.###......./####......./####......./.####....#./.#########./..#######../....###....",
        Icon::PartlyCloudy => ".........***../........*****./...####.*****./..#....#.****./..#.....#.**../.#.......##.../#..........#../#..........#../.##########...",
        Icon::Cloud => "....####...../...#....#..../...#.....##../.##........#./#...........#/#...........#/#...........#/.###########.",
        Icon::Rain => "....####...../...#....#..../...#.....##../.##........#./#...........#/#...........#/.###########./............./...*...*...*./..*...*...*..",
        Icon::Snow => "....#.#..../.....#...../.#...#...#./..#..#..#../#..#.#.#..#/.#.#####.#./#..#.#.#..#/..#..#..#../.#...#...#./.....#...../....#.#....",
        Icon::Storm => "....####...../...#....#..../...#.....##../.##........#./#...........#/#...........#/.####..*.###./......*....../.....***...../.......*...../......*......",
        Icon::Drop => "...#.../...#.../..###../..###../.#####./#######/#######/#######/.#####./..###..",
        Icon::Bolt => "...#./..##./.##../#####/..##./.##../.#...",
        Icon::Plug => "..#...#../..#...#../#########/#.......#/#.......#/.#.....#./..#####../....#..../....#....",
        Icon::Note => "..#####/..#####/..#...#/..#...#/..#...#/..#...#/.##..##/###.###/##..##.",
        Icon::Check => "......#/.....##/#...##./##.##../.###.../..#....",
    })
}

/// Coluna de `rows` pontos acesos de baixo para cima até `level` (0..=rows).
pub fn column(level: usize, rows: usize, lit: Dot) -> DotGrid {
    let mut g = DotGrid::blank(1, rows);
    for y in 0..rows {
        g.set(0, y, if rows - y <= level { lit } else { Dot::Dim });
    }
    g
}

/// Trilha de `count` pontos com a fração `value` acesa. Qualquer progresso acende ao menos um ponto,
/// e só 100% acende todos.
pub fn track(value: f32, count: usize, lit: Dot) -> Vec<Dot> {
    let v = if value.is_finite() { value.clamp(0.0, 1.0) } else { 0.0 };
    let n = if v <= 0.0 {
        0
    } else if v >= 1.0 {
        count
    } else {
        ((v * count as f32).round() as usize).clamp(1, count.saturating_sub(1).max(1))
    };
    (0..count).map(|i| if i < n { lit } else { Dot::Dim }).collect()
}

/// Trilha em que os passos anteriores a `now` estão acesos e o atual fica em destaque (horas do dia,
/// dias do mês).
pub fn steps(now: usize, count: usize) -> Vec<Dot> {
    (0..count)
        .map(|i| match i.cmp(&now) {
            std::cmp::Ordering::Less => Dot::On,
            std::cmp::Ordering::Equal => Dot::Accent,
            std::cmp::Ordering::Greater => Dot::Dim,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ICONS: [Icon; 12] = [
        Icon::Sun, Icon::Moon, Icon::PartlyCloudy, Icon::Cloud, Icon::Rain, Icon::Snow, Icon::Storm, Icon::Drop, Icon::Bolt,
        Icon::Plug, Icon::Note, Icon::Check,
    ];

    #[test]
    fn every_glyph_is_seven_rows_of_equal_width() {
        for c in "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ:,.\u{b0}\u{2212}+/% ".chars() {
            let art = glyph(c).unwrap_or_else(|| panic!("{c:?} sem desenho"));
            let rows: Vec<&str> = art.split('/').collect();
            assert_eq!(rows.len(), GLYPH_ROWS, "{c:?}");
            assert!(rows.iter().all(|r| r.len() == rows[0].len()), "{c:?} torto");
        }
    }

    #[test]
    fn digits_are_all_different() {
        let all: std::collections::HashSet<_> = ('0'..='9').map(|c| glyph(c).unwrap()).collect();
        assert_eq!(all.len(), 10);
    }

    #[test]
    fn every_weekday_and_month_has_all_its_letters() {
        use crate::time::ptbr;
        let words = (0..7).map(ptbr::weekday_short).chain((1..=12).map(ptbr::month_short));
        for w in words {
            for c in w.chars().flat_map(char::to_uppercase) {
                assert!(glyph(unaccent(c).0).is_some(), "{w}: {c:?}");
            }
        }
    }

    #[test]
    fn accents_sit_above_the_letter_instead_of_being_dropped() {
        assert_eq!(text("SAB").rows, GLYPH_ROWS);
        let g = text("s\u{e1}b");
        assert_eq!(g.rows, GLYPH_ROWS + ACCENT_ROWS);
        assert!((0..g.cols).any(|x| g.get(x, 0) == Dot::On));
    }

    #[test]
    fn text_width_and_unknown_characters() {
        assert_eq!(text("28").cols, 11);
        assert_eq!(text("").cols, 0);
        assert!(text("a\u{1f600}b").is_valid());
    }

    #[test]
    fn icons_are_rectangular() {
        for i in ICONS {
            let g = icon(i);
            assert!(g.is_valid() && g.cols > 2 && g.rows > 4, "{i:?}");
        }
    }

    #[test]
    fn track_never_lies_at_the_ends() {
        let lit = |v| track(v, 48, Dot::On).iter().filter(|d| **d == Dot::On).count();
        assert_eq!((lit(0.0), lit(0.001), lit(0.5), lit(0.999), lit(1.0)), (0, 1, 24, 47, 48));
        assert_eq!(lit(f32::NAN), 0);
        assert_eq!(lit(7.0), 48);
    }

    #[test]
    fn steps_and_columns() {
        assert_eq!(steps(1, 3), vec![Dot::On, Dot::Accent, Dot::Dim]);
        assert_eq!(column(1, 3, Dot::On).cells, vec![Dot::Dim, Dot::Dim, Dot::On]);
    }

    #[test]
    fn fit_only_shrinks() {
        let g = text("28");
        assert_eq!(g.fit(3.0, 100.0), 3.0);
        assert_eq!(g.fit(3.0, 22.0), 2.0);
    }
}
