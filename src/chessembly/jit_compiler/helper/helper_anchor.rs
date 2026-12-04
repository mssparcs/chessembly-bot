use super::util::wall_collision;
use super::{
    WallCollision,
    JitContext,
    Color
};

pub extern "C" fn jit_helper_peek<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>, dx: i8, dy: i8) {
    let ctx = unsafe { &mut *ctx_ptr };
    let board = unsafe { &*ctx.board };
    let color_on_start = board.color_on(&(ctx.start_pos_col as u8, ctx.start_pos_row as u8)).unwrap();
    let current_pos = ctx.current_position();
    let nx = current_pos.0 as i8 + dx * color_on_start.i8d();
    let ny = current_pos.1 as i8 - dy * color_on_start.i8d();
    
    if nx < 0 || nx >= SIZE as i8 || ny < 0 || ny >= SIZE as i8 {
        ctx.set_last_state(false);
        return;
    }

    let target_pos = (nx as u8, ny as u8);
    let wc = wall_collision(&current_pos, &color_on_start.i8v2(dx, dy), board, color_on_start);
    if wc != WallCollision::NoCollision || board.color_on(&target_pos).is_some() {
        ctx.set_last_state(false);
    } else {
        ctx.set_current_position(target_pos);
    }
}

pub extern "C" fn jit_helper_observe<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>, dx: i8, dy: i8) {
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
    if board.color_on(&target_pos).is_some() {
        ctx.set_last_state(false);
    }
}

pub extern "C" fn jit_helper_anchor<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>, dx: i8, dy: i8) {
    let ctx = unsafe { &mut *ctx_ptr };
    let board = unsafe { &*ctx.board };
    let color_on_start = board.color_on(&(ctx.start_pos_col as u8, ctx.start_pos_row as u8)).unwrap();
    let current_pos = ctx.current_position();
    let nx = current_pos.0 as i8 + dx * color_on_start.i8d();
    let ny = current_pos.1 as i8 - dy * color_on_start.i8d();
    
    let wc = wall_collision(&current_pos, &color_on_start.i8v2(dx, dy), board, color_on_start);
    if wc != WallCollision::NoCollision {
        ctx.set_last_state(false);
    } else {
        let target_pos = (nx as u8, ny as u8);
        ctx.set_current_position(target_pos);
    }
}

pub extern "C" fn jit_helper_absolute<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>, nx: i8, ny: i8) {
    let ctx = unsafe { &mut *ctx_ptr };
    let board = unsafe { &*ctx.board };
    if nx < 0 || ny < 0 || (nx >= SIZE as i8 && ny >= SIZE as i8) {
        ctx.set_last_state(false);
        return;
    }
    let color_on_start = board.color_on(&(ctx.start_pos_col as u8, ctx.start_pos_row as u8)).unwrap();
    let target_pos = match color_on_start {
        Color::White => (nx, ny),
        Color::Black => (SIZE as i8 - 1 - nx, SIZE as i8 - 1 - ny)
    };
    let tx = if nx >= SIZE as i8 { ctx.start_pos_col as u8 } else { target_pos.0 as u8 };
    let ty = if ny >= SIZE as i8 { ctx.start_pos_row as u8 } else { target_pos.1 as u8 };
    ctx.set_current_position((tx, ty));
}
