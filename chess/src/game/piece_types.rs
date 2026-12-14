use std::fmt;

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum ColorType {
    White, Black,
}
impl ColorType {
    pub fn opposite(self) -> Self {
        match self {
            Color::White => Color::Black,
            Color::Black => Color::White,
        }
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum PieceType {
    Pawn, Knight, Bishop, Rook, King, Queen
}
impl PieceType {
    pub fn notation_letter(self) -> &str {
        match self {
            PieceType::Pawn => "",
            PieceType::Knight => "N",
            PieceType::Bishop => "B",
            PieceType::Rook => "R",
            PieceType::King => "K",
            PieceType::Queen => "Q",
        }
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct Piece {
    pub pColor: Color,
    pub pType: PieceType,
}
impl Piece {
    pub fn new(pColor: Color, pType: PieceType) -> Self {
        Self {pColor, pType}
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct Square {
    pub row: usize,
    pub col: usize,
}
impl Square {
    pub fn new(row: usize, col: usize) -> Option<Self> {
        if row < 8 && col < 8 {
            Some(Self {row, col})
        }
        else {
            None
        }
    }
    pub fn offset(self, d_row: i32, d_col:i32) -> Option<Self> {
        let r: i32 = self.row as i32 + d_row;
        let c: i32 = self.row as i32 + d_col;
        if (0..8).contains(&r) && (0..8).contains(&c) {
            Some(Self {row: r as usize, col: c as usize})
        }
        else {
            None
        }
    }
    pub fn translate_notation_to_square(s: &str) -> Option<Self> {
        let bytes = s.as_bytes();
        if bytes.len() != 2 {
            return None;
        }
        let c = bytes[0];
        let r = bytes[1];
        if !(b'a'..=b'h').contains(&c) || !(b'1'..=b'8').contains(&r) {
            return None;
        }
        Some(Self {row: (r - b'1') as usize, col: (c - b'a') as usize})
    }
}
