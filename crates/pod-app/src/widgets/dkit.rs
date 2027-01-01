//! Peças comuns do tema "Pontos": numerais e ícones em pontos, legendas e botões laranja.

use pod_model::dots::{self, Dot, Icon};
use pod_model::view::{Align, Fill, Kind, Len, Node, Role, TextStyle};
use pod_model::widget::LocalId;

/// Diâmetro do anel que acompanha a ponta redonda de uma pílula de uma linha.
pub const RING_ROW: f32 = 74.0;
/// Diâmetro do anel nos cartões de duas linhas.
pub const RING_BIG: f32 = 168.0;

/// Texto em pontos com passo `want`, reduzido se não couber em `max_w`.
pub fn digits(s: &str, want: f32, max_w: f32, role: Role, label: &str) -> Node {
    let g = dots::text(s);
    let pitch = g.fit(want, max_w);
    Node::dots(g, pitch, role, label)
}

pub fn icon(i: Icon, pitch: f32, role: Role, label: &str) -> Node {
    Node::dots(dots::icon(i), pitch, role, label)
}

/// Texto normal de uma linha, na largura toda.
pub fn words(s: &str, style: TextStyle, role: Role, align: Align) -> Node {
    wrapped(s, style, role, align, 1)
}

/// Texto normal que pode quebrar em `lines` linhas.
pub fn wrapped(s: &str, style: TextStyle, role: Role, align: Align, lines: u8) -> Node {
    Node::new(Kind::Text { text: s.to_string(), style, role, align, max_lines: lines }).size(Len::Fill(1), Len::Auto)
}

/// Botão laranja com texto. `label` é o nome acessível.
pub fn pill(id: u32, text: &str, label: &str, w: f32, h: f32) -> Node {
    let style = if h < 22.0 { TextStyle::Caption } else { TextStyle::Label };
    let inner = Node::column(0.0, 0.0, vec![words(text, style, Role::OnFill, Align::Center)]).centered().fill();
    Node::tap(LocalId(id), label, w, h, Node::plate(Fill::Signal, h / 2.0, 0.0, inner))
}

/// Botão redondo com um símbolo; `solid` = laranja, senão discreto.
pub fn round_button(id: u32, glyph: &str, label: &str, d: f32, solid: bool) -> Node {
    let (fill, role) = if solid { (Fill::Signal, Role::OnFill) } else { (Fill::Plain, Role::Primary) };
    let style = if d >= 36.0 { TextStyle::Title } else if d >= 26.0 { TextStyle::Body } else { TextStyle::Caption };
    let inner = Node::column(0.0, 0.0, vec![words(glyph, style, role, Align::Center)]).centered().fill();
    Node::tap(LocalId(id), label, d, d, Node::plate(fill, d / 2.0, 0.0, inner))
}

/// Anel com a fração `value` acesa e qualquer coisa no centro.
pub fn ring(value: f32, size: f32, lit: Dot, label: String, center: Node) -> Node {
    let (count, dot) = ring_spec(size);
    Node::layers(vec![Node::dot_ring(dots::track(value, count, lit), dot, size, label), center])
}

/// Quantos pontos e de que tamanho: o respiro entre eles fica parecido em qualquer diâmetro.
fn ring_spec(size: f32) -> (usize, f32) {
    if size >= 130.0 {
        (48, 6.0)
    } else if size >= 90.0 {
        (40, 4.0)
    } else {
        (36, 3.6)
    }
}

/// Nome à esquerda (largura natural) e legenda à direita com todo o resto da linha.
pub fn heading(name: &str, note: &str) -> Node {
    Node::row(8.0, 0.0, vec![
        words(name, TextStyle::Label, Role::Primary, Align::Start).size(Len::Auto, Len::Auto),
        words(note, TextStyle::Caption, Role::Secondary, Align::End),
    ])
    .size(Len::Fill(1), Len::Auto)
}

/// Espaço fixo no fim de uma linha, para o texto não entrar na curva da pílula.
pub fn tail(w: f32) -> Node {
    Node::spacer().size(Len::Fixed(w), Len::Fixed(1.0))
}

/// Coluna que ocupa o resto da linha.
pub fn side(gap: f32, kids: Vec<Node>) -> Node {
    Node::column(gap, 0.0, kids).size(Len::Fill(1), Len::Auto)
}
