use super::super::{
    DeltaPosition,
    WallCollision,
    JitContext,
    ChessMove,
    MoveType,
    PieceSpan,
    Position,
    Board,
    Color,
};
use crate::chessembly::ChessMoveUnit;
use std::cmp::Ordering;

pub fn wall_collision<const MACHO: bool, const SIZE: usize>(anchor: &Position, delta: &DeltaPosition, board: &Board<MACHO, SIZE>, color: Color) -> WallCollision {
    let a0 = (anchor.0 as i8) + delta.0;
    let a1 = (anchor.1 as i8) - delta.1;
    match (a0.cmp(&0), a0.cmp(&(board.get_width() as i8)), a1.cmp(&0), a1.cmp(&(board.get_height() as i8))) {
        (Ordering::Less, _, Ordering::Less, _) => if color == Color::White { WallCollision::CornerTopLeft } else { WallCollision::CornerBottomRight }
        (_, Ordering::Equal, Ordering::Less, _) => if color == Color::White { WallCollision::CornerTopRight } else { WallCollision::CornerBottomLeft }
        (_, Ordering::Greater, Ordering::Less, _) => if color == Color::White { WallCollision::CornerTopRight } else { WallCollision::CornerBottomLeft }
        (Ordering::Less, _, _, Ordering::Equal) => if color == Color::White { WallCollision::CornerBottomLeft } else { WallCollision::CornerTopRight }
        (Ordering::Less, _, _, Ordering::Greater) => if color == Color::White { WallCollision::CornerBottomLeft } else { WallCollision::CornerTopRight }
        (_, Ordering::Equal, _, Ordering::Equal) => if color == Color::White { WallCollision::CornerBottomRight } else { WallCollision::CornerTopLeft }
        (_, Ordering::Greater, _, Ordering::Greater) => if color == Color::White { WallCollision::CornerBottomRight } else { WallCollision::CornerTopLeft }
        (Ordering::Less, _, _, _) => if color == Color::White { WallCollision::EdgeLeft } else { WallCollision::EdgeRight }
        (_, Ordering::Equal, _, _) => if color == Color::White { WallCollision::EdgeRight } else { WallCollision::EdgeLeft }
        (_, Ordering::Greater, _, _) => if color == Color::White { WallCollision::EdgeRight } else { WallCollision::EdgeLeft }
        (_, _, Ordering::Less, _) => if color == Color::White { WallCollision::EdgeTop } else { WallCollision::EdgeBottom }
        (_, _, _, Ordering::Equal) => if color == Color::White { WallCollision::EdgeBottom } else { WallCollision::EdgeTop }
        (_, _, _, Ordering::Greater) => if color == Color::White { WallCollision::EdgeBottom } else { WallCollision::EdgeTop }
        _ => WallCollision::NoCollision
    }
}

pub fn is_friendly<'a, const MACHO: bool, const SIZE: usize>(pos: Position, board: &Board<'a, MACHO, SIZE>, color: Color) -> bool {
    if let PieceSpan::Piece(p) = &board.board[pos.1 as usize][pos.0 as usize] {
        p.color == color
    } else {
        false
    }
}

pub fn is_enemy<'a, const MACHO: bool, const SIZE: usize>(pos: Position, board: &Board<'a, MACHO, SIZE>, color: Color) -> bool {
    if let PieceSpan::Piece(p) = &board.board[pos.1 as usize][pos.0 as usize] {
        p.color == color.invert()
    } else {
        false
    }
}

#[allow(dead_code)]
fn push_node<'a, const MACHO: bool, const SIZE: usize>(ctx: &mut JitContext<'a, MACHO, SIZE>, node: ChessMoveUnit<'a>) {
    let m_idx = (ctx.multiple_stack_len - 1) as usize;
    let ignore = (ctx.multiple_stack_len > 0) && (ctx.multiple_stack_has_value[m_idx] != 0);

    let nodes = unsafe { &mut *ctx.nodes };

    if ignore {
        if nodes.len() > 0 {
            let mut last = nodes.pop().unwrap();
            if let ChessMove::Multiple(m) = &mut last {
                m.push(node);
                nodes.push(last);
            }   
            else if let ChessMove::Single(s) = last {
                nodes.push(ChessMove::Multiple(vec![s, node]));
            }
        }
    }
    else {
        push_single_node(ctx, node.move_type, node.move_to, node.take);
    }
}

#[allow(dead_code)]
fn build_node<'a, const MACHO: bool, const SIZE: usize>(ctx: &mut JitContext<'a, MACHO, SIZE>, move_type: MoveType, move_to: Position, take: Position) -> ChessMoveUnit<'a> {
    let from = (ctx.start_pos_col as u8, ctx.start_pos_row as u8);
    
    let state_change = if ctx.state_change_len > 0 {
        let mut sc_vec = Vec::new();
        for i in 0..ctx.state_change_len as usize {
            let key_slice = unsafe {
                std::slice::from_raw_parts(ctx.state_change_keys[i], ctx.state_change_key_lens[i] as usize)
            };
            let key = std::str::from_utf8(key_slice).unwrap_or("");
            sc_vec.push((key, ctx.state_change_vals[i]));
        }
        Some(sc_vec)
    } else {
        None
    };

    let transition = ctx.get_transition();

    ChessMoveUnit {
        from,
        take,
        move_to,
        move_type,
        state_change,
        transition
    }
}

pub fn push_single_node<'a, const MACHO: bool, const SIZE: usize>(ctx: &mut JitContext<'a, MACHO, SIZE>, move_type: MoveType, move_to: Position, take: Position) {
    let from = (ctx.start_pos_col as u8, ctx.start_pos_row as u8);
    
    let state_change = if ctx.state_change_len > 0 {
        let mut sc_vec = Vec::new();
        for i in 0..ctx.state_change_len as usize {
            let key_slice = unsafe {
                std::slice::from_raw_parts(ctx.state_change_keys[i], ctx.state_change_key_lens[i] as usize)
            };
            let key = std::str::from_utf8(key_slice).unwrap_or("");
            sc_vec.push((key, ctx.state_change_vals[i]));
        }
        Some(sc_vec)
    } else {
        None
    };

    let transition = if !ctx.transition_ptr.is_null() {
        let tr_slice = unsafe {
            std::slice::from_raw_parts(ctx.transition_ptr, ctx.transition_len as usize)
        };
        std::str::from_utf8(tr_slice).ok()
    } else {
        None
    };

    unsafe {
        (*ctx.nodes).push(ChessMove::Single(ChessMoveUnit {
            from,
            take,
            move_to,
            move_type,
            state_change,
            transition,
        }));
    }
}
