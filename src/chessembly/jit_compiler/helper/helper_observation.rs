use crate::chessembly::MoveGen;

use super::util::wall_collision;
use super::{
    WallCollision,
    JitContext,
    Color
};

pub extern "C" fn jit_helper_color_on_white<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>, dx: i8, dy: i8) {
    let ctx = unsafe { &mut *ctx_ptr };
    let board = unsafe { &*ctx.board };
    let color_on_start = board.color_on(&(ctx.start_pos_col as u8, ctx.start_pos_row as u8)).unwrap();
    let current_pos = ctx.current_position();
    let nx = current_pos.0 as i8 + dx * color_on_start.i8d();
    let ny = current_pos.1 as i8 - dy * color_on_start.i8d();
    
    let wc = wall_collision(&current_pos, &color_on_start.i8v2(dx, dy), board, color_on_start);
    if wc != WallCollision::NoCollision {
        ctx.set_last_state(false);
        return;
    }

    let target_pos = (nx as u8, ny as u8);
    let color_on_target = board.color_on(&target_pos);
    if let Some(color) = color_on_target {
        ctx.set_last_state(color == Color::White);
    }
    else {
        ctx.set_last_state(false);
    }
}

pub extern "C" fn jit_helper_color_on_black<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>, dx: i8, dy: i8) {
    let ctx = unsafe { &mut *ctx_ptr };
    let board = unsafe { &*ctx.board };
    let color_on_start = board.color_on(&(ctx.start_pos_col as u8, ctx.start_pos_row as u8)).unwrap();
    let current_pos = ctx.current_position();
    let nx = current_pos.0 as i8 + dx * color_on_start.i8d();
    let ny = current_pos.1 as i8 - dy * color_on_start.i8d();
    
    let wc = wall_collision(&current_pos, &color_on_start.i8v2(dx, dy), board, color_on_start);
    if wc != WallCollision::NoCollision {
        ctx.set_last_state(false);
        return;
    }

    let target_pos = (nx as u8, ny as u8);
    let color_on_target = board.color_on(&target_pos);
    if let Some(color) = color_on_target {
        ctx.set_last_state(color == Color::Black);
    }
    else {
        ctx.set_last_state(false);
    }
}

pub extern "C" fn jit_helper_is_friendly<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>, dx: i8, dy: i8) {
    let ctx = unsafe { &mut *ctx_ptr };
    let board = unsafe { &*ctx.board };
    let color_on_start = board.color_on(&(ctx.start_pos_col as u8, ctx.start_pos_row as u8)).unwrap();
    let current_pos = ctx.current_position();
    let nx = current_pos.0 as i8 + dx * color_on_start.i8d();
    let ny = current_pos.1 as i8 - dy * color_on_start.i8d();
    
    let wc = wall_collision(&current_pos, &color_on_start.i8v2(dx, dy), board, color_on_start);
    if wc != WallCollision::NoCollision {
        ctx.set_last_state(false);
        return;
    }
    let target_pos = (nx as u8, ny as u8);
    ctx.set_last_state(board.color_on(&target_pos) == Some(color_on_start));
}

pub extern "C" fn jit_helper_is_enemy<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>, dx: i8, dy: i8) {
    let ctx = unsafe { &mut *ctx_ptr };
    let board = unsafe { &*ctx.board };
    let color_on_start = board.color_on(&(ctx.start_pos_col as u8, ctx.start_pos_row as u8)).unwrap();
    let current_pos = ctx.current_position();
    let nx = current_pos.0 as i8 + dx * color_on_start.i8d();
    let ny = current_pos.1 as i8 - dy * color_on_start.i8d();
    
    let wc = wall_collision(&current_pos, &color_on_start.i8v2(dx, dy), board, color_on_start);
    if wc != WallCollision::NoCollision {
        ctx.set_last_state(false);
        return;
    }
    let target_pos = (nx as u8, ny as u8);
    ctx.set_last_state(board.color_on(&target_pos) == Some(color_on_start.invert()));
}

pub extern "C" fn jit_helper_piece<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>, name_ptr: *const u8, name_len: usize) {
    let ctx = unsafe { &mut *ctx_ptr };
    let board = unsafe { &*ctx.board };
    let name = unsafe { std::str::from_utf8(std::slice::from_raw_parts(name_ptr, name_len)).unwrap_or("") };
    let start_pos = (ctx.start_pos_col as u8, ctx.start_pos_row as u8);
    ctx.set_last_state(board.piece_on(&start_pos) == Some(name));
}

pub extern "C" fn jit_helper_color_white<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>) {
    let ctx = unsafe { &mut *ctx_ptr };
    let board = unsafe { &*ctx.board };
    let start_pos = (ctx.start_pos_col as u8, ctx.start_pos_row as u8);
    ctx.set_last_state(board.color_on(&start_pos) == Some(Color::White));
}

pub extern "C" fn jit_helper_color_black<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>) {
    let ctx = unsafe { &mut *ctx_ptr };
    let board = unsafe { &*ctx.board };
    let start_pos = (ctx.start_pos_col as u8, ctx.start_pos_row as u8);
    ctx.set_last_state(board.color_on(&start_pos) == Some(Color::Black));
}

pub extern "C" fn jit_helper_piece_on<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>, name_ptr: *const u8, name_len: usize, packed_delta: u64) {
    let ctx = unsafe { &mut *ctx_ptr };
    let board = unsafe { &*ctx.board };
    let color_on_start = board.color_on(&(ctx.start_pos_col as u8, ctx.start_pos_row as u8)).unwrap();
    let name = unsafe { std::str::from_utf8(std::slice::from_raw_parts(name_ptr, name_len)).unwrap_or("") };
    
    // 32비트 압축 정보로부터 dx, dy 부호 정밀 해석 복원
    let dx = (packed_delta & 0xFF) as i8;
    let dy = ((packed_delta >> 8) & 0xFF) as i8;

    let current_pos = ctx.current_position();
    let nx = current_pos.0 as i8 + dx * color_on_start.i8d();
    let ny = current_pos.1 as i8 - dy * color_on_start.i8d();

    let target_pos = (nx as u8, ny as u8);
    let wc = wall_collision(&current_pos, &color_on_start.i8v2(dx, dy), board, color_on_start);
    if wc != WallCollision::NoCollision {
        ctx.set_last_state(false);
        return;
    }

    ctx.set_last_state(board.piece_on(&target_pos) == Some(name));
}

pub extern "C" fn jit_helper_get_wc<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>, dx: i8, dy: i8) -> WallCollision {
    let ctx = unsafe { &mut *ctx_ptr };
    let board = unsafe { &*ctx.board };
    let current_pos = ctx.current_position();
    let color_on_start = board.color_on(&(ctx.start_pos_col as u8, ctx.start_pos_row as u8)).unwrap();
    let wc = wall_collision(&current_pos, &color_on_start.i8v2(dx, dy), board, color_on_start);
    return wc;
}

pub extern "C" fn jit_helper_bound<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>, dx: i8, dy: i8) {
    let ctx = unsafe { &mut *ctx_ptr };
    ctx.set_last_state(jit_helper_get_wc(ctx_ptr, dx, dy) != WallCollision::NoCollision);
}

pub extern "C" fn jit_helper_edge<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>, dx: i8, dy: i8) {
    let ctx = unsafe { &mut *ctx_ptr };
    ctx.set_last_state(matches!(jit_helper_get_wc(ctx_ptr, dx, dy), WallCollision::EdgeTop | WallCollision::EdgeBottom | WallCollision::EdgeLeft | WallCollision::EdgeRight));
}

pub extern "C" fn jit_helper_corner<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>, dx: i8, dy: i8) {
    let ctx = unsafe { &mut *ctx_ptr };
    ctx.set_last_state(matches!(jit_helper_get_wc(ctx_ptr, dx, dy), WallCollision::CornerBottomLeft | WallCollision::CornerBottomRight | WallCollision::CornerTopLeft | WallCollision::CornerTopRight));
}

pub extern "C" fn jit_helper_edge_top<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>, dx: i8, dy: i8) {
    let ctx = unsafe { &mut *ctx_ptr };
    ctx.set_last_state(matches!(jit_helper_get_wc(ctx_ptr, dx, dy), WallCollision::EdgeTop));
}

pub extern "C" fn jit_helper_edge_left<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>, dx: i8, dy: i8) {
    let ctx = unsafe { &mut *ctx_ptr };
    ctx.set_last_state(matches!(jit_helper_get_wc(ctx_ptr, dx, dy), WallCollision::EdgeLeft));
}

pub extern "C" fn jit_helper_edge_right<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>, dx: i8, dy: i8) {
    let ctx = unsafe { &mut *ctx_ptr };
    ctx.set_last_state(matches!(jit_helper_get_wc(ctx_ptr, dx, dy), WallCollision::EdgeRight));
}

pub extern "C" fn jit_helper_edge_bottom<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>, dx: i8, dy: i8) {
    let ctx = unsafe { &mut *ctx_ptr };
    ctx.set_last_state(matches!(jit_helper_get_wc(ctx_ptr, dx, dy), WallCollision::EdgeBottom));
}

pub extern "C" fn jit_helper_corner_top_left<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>, dx: i8, dy: i8) {
    let ctx = unsafe { &mut *ctx_ptr };
    ctx.set_last_state(matches!(jit_helper_get_wc(ctx_ptr, dx, dy), WallCollision::CornerTopLeft));
}

pub extern "C" fn jit_helper_corner_top_right<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>, dx: i8, dy: i8) {
    let ctx = unsafe { &mut *ctx_ptr };
    ctx.set_last_state(matches!(jit_helper_get_wc(ctx_ptr, dx, dy), WallCollision::CornerTopRight));
}

pub extern "C" fn jit_helper_corner_bottom_left<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>, dx: i8, dy: i8) {
    let ctx = unsafe { &mut *ctx_ptr };
    ctx.set_last_state(matches!(jit_helper_get_wc(ctx_ptr, dx, dy), WallCollision::CornerBottomLeft));
}

pub extern "C" fn jit_helper_corner_bottom_right<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>, dx: i8, dy: i8) {
    let ctx = unsafe { &mut *ctx_ptr };
    ctx.set_last_state(matches!(jit_helper_get_wc(ctx_ptr, dx, dy), WallCollision::CornerBottomRight));
}

pub extern "C" fn jit_helper_check<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>) {
    let ctx = unsafe { &mut *ctx_ptr };
    let board = unsafe { &*ctx.board };
    let color_on_start = board.color_on(&(ctx.start_pos_col as u8, ctx.start_pos_row as u8)).unwrap();

    // let danger_zones = MoveGen::get_danger_zones::<MACHO, SIZE>(board, color_on_start);
    let danger_zones = MoveGen::get_danger_zones::<MACHO, SIZE>(&mut board.clone(), color_on_start); // ??????
    let is_check = danger_zones
        .iter()
        .any(|x| board.piece_on(x) == Some("king"));

    ctx.set_last_state(is_check);
}

pub extern "C" fn jit_helper_danger<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>, dx: i8, dy: i8) {
    let ctx = unsafe { &mut *ctx_ptr };
    let board = unsafe { &*ctx.board };
    let color_on_start = board.color_on(&(ctx.start_pos_col as u8, ctx.start_pos_row as u8)).unwrap();
    // let danger_zones = MoveGen::get_danger_zones::<MACHO, SIZE>(&mut board.clone(), color_on_start);
    let danger_zones = MoveGen::get_danger_zones::<MACHO, SIZE>(&mut board.clone(), color_on_start); // ??????
    let current_pos = ctx.current_position();
    let nx = current_pos.0 as i8 + dx * color_on_start.i8d();
    let ny = current_pos.1 as i8 - dy * color_on_start.i8d();
    
    if nx < 0 || nx >= SIZE as i8 || ny < 0 || ny >= SIZE as i8 {
        ctx.set_last_state(false);
        return;
    }

    let target_pos = (nx as u8, ny as u8);
    let wc = wall_collision(&current_pos, &color_on_start.i8v2(dx, dy), board, color_on_start);
    if wc != WallCollision::NoCollision {
        ctx.set_last_state(false);
    }
    else {
        let is_check = danger_zones.iter().any(|x| *x == target_pos);
        ctx.set_last_state(is_check);
    }
}
