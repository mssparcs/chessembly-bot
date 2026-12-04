use super::util::{
    push_single_node,
    wall_collision,
    is_friendly,
    is_enemy
};
use super::{
    WallCollision,
    JitContext,
    ChessMove,
    MoveType
};

pub extern "C" fn jit_helper_move<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>, dx: i8, dy: i8) {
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

    if is_friendly(target_pos, board, color_on_start) {
        ctx.set_last_state(false);
    } else if is_enemy(target_pos, board, color_on_start) {
        ctx.set_last_state(false);
    } else {
        ctx.set_current_position(target_pos);
        push_single_node(ctx, MoveType::Move, target_pos, target_pos);
        ctx.set_last_state(true);
    }
}

pub extern "C" fn jit_helper_shift<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>, dx: i8, dy: i8) {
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
    if is_friendly(target_pos, board, color_on_start) {
        ctx.set_current_position(target_pos);
        push_single_node(ctx, MoveType::Shift, target_pos, target_pos);
    } else if is_enemy(target_pos, board, color_on_start) {
        ctx.set_current_position(target_pos);
        push_single_node(ctx, MoveType::Shift, target_pos, target_pos);
    } else {
        ctx.set_current_position(target_pos);
    }
}

pub extern "C" fn jit_helper_take<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>, dx: i8, dy: i8) {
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
    
    if is_friendly(target_pos, board, color_on_start) {
        ctx.set_last_state(false);
    } else if is_enemy(target_pos, board, color_on_start) {
        ctx.set_current_position(target_pos);
        push_single_node(ctx, MoveType::Take, target_pos, target_pos);
        let t_idx = (ctx.take_stack_len - 1) as usize;
        ctx.take_stack_cols[t_idx] = target_pos.0 as u64;
        ctx.take_stack_rows[t_idx] = target_pos.1 as u64;
        ctx.take_stack_has_value[t_idx] = 1;
    } else {
        ctx.set_current_position(target_pos);
    }
}

pub extern "C" fn jit_helper_take_move<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>, dx: i8, dy: i8) {
    let ctx = unsafe { &mut *ctx_ptr };
    let board = unsafe { &*ctx.board };
    let current_pos = ctx.current_position();
    let color_on_start = board.color_on(&(ctx.start_pos_col as u8, ctx.start_pos_row as u8)).unwrap();
    let nx = current_pos.0 as i8 + dx * color_on_start.i8d();
    let ny = current_pos.1 as i8 - dy * color_on_start.i8d();
    
    let wc = wall_collision(&current_pos, &color_on_start.i8v2(dx, dy), board, color_on_start);
    if wc != WallCollision::NoCollision {
        ctx.set_last_state(false);
        return;
    }
    let target_pos = (nx as u8, ny as u8);
    
    if is_friendly(target_pos, board, color_on_start) {
        ctx.set_last_state(false);
    } else if is_enemy(target_pos, board, color_on_start) {
        ctx.set_current_position(target_pos);
        push_single_node(ctx, MoveType::TakeMove, target_pos, target_pos);
        ctx.set_last_state(false);
    } else {
        ctx.set_current_position(target_pos);
        push_single_node(ctx, MoveType::TakeMove, target_pos, target_pos);
        ctx.set_last_state(true);
    }
}

pub extern "C" fn jit_helper_jump<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>, dx: i8, dy: i8) {
    let ctx = unsafe { &mut *ctx_ptr };
    let board = unsafe { &*ctx.board };
    let color_on_start = board.color_on(&(ctx.start_pos_col as u8, ctx.start_pos_row as u8)).unwrap();
    let t_idx = (ctx.take_stack_len - 1) as usize;

    if ctx.take_stack_has_value[t_idx] == 1 {
        let tp = (ctx.take_stack_cols[t_idx] as u8, ctx.take_stack_rows[t_idx] as u8);
        unsafe {
            let nodes = &mut *ctx.nodes;
            if let Some(pos) = nodes.iter().position(|x| match x {
                ChessMove::Single(n) => n.move_type == MoveType::Take && n.take == tp, // ?
                ChessMove::Multiple(_) => false
            }) {
                nodes.swap_remove(pos);
            }
        }

        if dx != 0 || dy != 0 {
            let cur = ctx.current_position();
            let nx = cur.0 as i8 + dx * color_on_start.i8d();
            let ny = cur.1 as i8 - dy * color_on_start.i8d();
            if nx < 0 || nx >= SIZE as i8 || ny < 0 || ny >= SIZE as i8 {
                ctx.set_last_state(false);
            }
            else {
                let target_pos = (nx as u8, ny as u8);
                let wc = wall_collision(&cur, &color_on_start.i8v2(dx, dy), board, color_on_start);
                if wc == WallCollision::NoCollision && board.color_on(&target_pos).is_none() {
                    ctx.set_current_position(target_pos);
                    push_single_node(ctx, MoveType::TakeJump, target_pos, tp);
                    return;
                }
            }
        }
    }

    ctx.set_last_state(false);
}

pub extern "C" fn jit_helper_catch<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>, dx: i8, dy: i8) {
    let ctx = unsafe { &mut *ctx_ptr };
    let board = unsafe { &*ctx.board };
    let current_pos = ctx.current_position();
    let color_on_start = board.color_on(&(ctx.start_pos_col as u8, ctx.start_pos_row as u8)).unwrap();
    let nx = current_pos.0 as i8 + dx * color_on_start.i8d();
    let ny = current_pos.1 as i8 - dy * color_on_start.i8d();

    let wc = wall_collision(&current_pos, &color_on_start.i8v2(dx, dy), board, color_on_start);
    if wc != WallCollision::NoCollision {
        ctx.set_last_state(false);
        return;
    }
    let target_pos = (nx as u8, ny as u8);

    if is_friendly(target_pos, board, color_on_start) {
        ctx.set_last_state(false);
    } else if is_enemy(target_pos, board, color_on_start) {
        push_single_node(ctx, MoveType::Catch, (ctx.start_pos_col as u8, ctx.start_pos_row as u8), target_pos);
    } else {
        ctx.set_last_state(false);
    }
}

pub extern "C" fn jit_helper_place_move<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>, name_ptr: *const u8, name_len: usize, packed_delta: u64) {
    let ctx = unsafe { &mut *ctx_ptr };
    let board = unsafe { &*ctx.board };
    let color_on_start = board.color_on(&(ctx.start_pos_col as u8, ctx.start_pos_row as u8)).unwrap();
    // let name = unsafe { std::str::from_utf8(std::slice::from_raw_parts(name_ptr, name_len)).unwrap_or("") };
    
    // 32비트 압축 정보로부터 dx, dy 부호 정밀 해석 복원
    let dx = (packed_delta & 0xFF) as i8;
    let dy = ((packed_delta >> 8) & 0xFF) as i8;

    let current_pos = ctx.current_position();
    let nx = current_pos.0 as i8 + dx * color_on_start.i8d();
    let ny = current_pos.1 as i8 - dy * color_on_start.i8d();

    let target_pos = (nx as u8, ny as u8);
    ctx.transition_ptr = name_ptr;
    ctx.transition_len = name_len as u64;

    let wc = wall_collision(&current_pos, &color_on_start.i8v2(dx, dy), board, color_on_start);
    if wc != WallCollision::NoCollision {
        ctx.set_last_state(false);
        return;
    }

    if is_friendly(target_pos, board, color_on_start) {
        ctx.set_last_state(false);
    } else if is_enemy(target_pos, board, color_on_start) {
        ctx.set_last_state(false);
    } else {
        ctx.set_current_position(target_pos);
        push_single_node(ctx, MoveType::PlaceMove, target_pos, target_pos);
        ctx.set_last_state(true);
    }

    // ctx.set_last_state(board.piece_on(&target_pos) == Some(name));
}

pub extern "C" fn jit_helper_place_stay<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>, name_ptr: *const u8, name_len: usize, packed_delta: u64) {
    let ctx = unsafe { &mut *ctx_ptr };
    let board = unsafe { &*ctx.board };
    let color_on_start = board.color_on(&(ctx.start_pos_col as u8, ctx.start_pos_row as u8)).unwrap();
    // let name = unsafe { std::str::from_utf8(std::slice::from_raw_parts(name_ptr, name_len)).unwrap_or("") };
    
    // 32비트 압축 정보로부터 dx, dy 부호 정밀 해석 복원
    let dx = (packed_delta & 0xFF) as i8;
    let dy = ((packed_delta >> 8) & 0xFF) as i8;

    let current_pos = ctx.current_position();
    let nx = current_pos.0 as i8 + dx * color_on_start.i8d();
    let ny = current_pos.1 as i8 - dy * color_on_start.i8d();

    let target_pos = (nx as u8, ny as u8);
    ctx.transition_ptr = name_ptr;
    ctx.transition_len = name_len as u64;

    let wc = wall_collision(&current_pos, &color_on_start.i8v2(dx, dy), board, color_on_start);
    if wc != WallCollision::NoCollision {
        ctx.set_last_state(false);
        return;
    }

    if is_friendly(target_pos, board, color_on_start) {
        ctx.set_last_state(false);
    } else if is_enemy(target_pos, board, color_on_start) {
        ctx.set_last_state(false);
    } else {
        ctx.set_current_position(target_pos);
        push_single_node(ctx, MoveType::PlaceStay, target_pos, target_pos);
        ctx.set_last_state(true);
    }

    // ctx.set_last_state(board.piece_on(&target_pos) == Some(name));
}
