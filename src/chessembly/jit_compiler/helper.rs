mod helper_observation;
mod helper_movements;
mod helper_anchor;
mod helper_memory;
pub mod util;
use super::{
    WallCollision,
    JitContext,
    ChessMove,
    MoveType,
    Color,
};
pub use helper_observation::*;
pub use helper_movements::*;
pub use helper_anchor::*;
pub use helper_memory::*;
use std::ptr;

pub extern "C" fn rust_helper_should_skip<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>) -> bool {
    let ctx = unsafe { &*ctx_ptr };
    !ctx.last_state()
}

pub extern "C" fn jit_helper_not<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>) {
    let ctx = unsafe { &mut *ctx_ptr };
    let state = ctx.last_state();
    ctx.set_last_state(!state);
}

pub extern "C" fn jit_helper_block_open<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>, close_index: u64) {
    let ctx = unsafe { &mut *ctx_ptr };
    let cur = ctx.current_position();
    
    let len = ctx.position_stack_len as usize;
    ctx.position_stack_cols[len] = cur.0 as u64;
    ctx.position_stack_rows[len] = cur.1 as u64;
    ctx.position_stack_closes[len] = close_index;
    ctx.position_stack_len += 1;

    let t_len = ctx.take_stack_len as usize;
    if t_len > 0 && ctx.take_stack_has_value[t_len - 1] == 1 {
        ctx.take_stack_cols[t_len] = ctx.take_stack_cols[t_len - 1];
        ctx.take_stack_rows[t_len] = ctx.take_stack_rows[t_len - 1];
        ctx.take_stack_has_value[t_len] = 1;
    } else {
        ctx.take_stack_has_value[t_len] = 0;
    }
    ctx.take_stack_len += 1;

    let s_len = ctx.states_len as usize;
    ctx.states[s_len] = 1; // push true
    ctx.states_len += 1;
}

pub extern "C" fn jit_helper_block_close<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>) {
    let ctx = unsafe { &mut *ctx_ptr };
    if ctx.position_stack_len > 1 {
        ctx.position_stack_len -= 1;
    }
    if ctx.take_stack_len > 1 {
        ctx.take_stack_len -= 1;
    }
    if ctx.states_len > 1 {
        ctx.states_len -= 1;
    }
}

pub extern "C" fn jit_helper_transition_erase<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>) {
    let ctx = unsafe { &mut *ctx_ptr };
    ctx.transition_ptr = ptr::null();
    ctx.transition_len = 0;
}

pub extern "C" fn jit_helper_transition<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>, name_ptr: *const u8, name_len: usize) {
    let ctx = unsafe { &mut *ctx_ptr };
    ctx.transition_ptr = name_ptr;
    ctx.transition_len = name_len as u64;
}

pub extern "C" fn rust_helper_do<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>) {
    let ctx = unsafe { &mut *ctx_ptr };
    let len = ctx.states_len as usize;
    ctx.states[len] = 1; // push true
    ctx.states_len += 1;
}

pub extern "C" fn rust_helper_while_check<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>) -> bool {
    let ctx = unsafe { &*ctx_ptr };
    ctx.last_state()
}

pub extern "C" fn rust_helper_while_exit<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>) {
    let ctx = unsafe { &mut *ctx_ptr };
    if ctx.states_len > 1 {
        ctx.states_len -= 1;
    }
}

pub extern "C" fn rust_helper_jmp_check<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>) -> bool {
    let ctx = unsafe { &*ctx_ptr };
    ctx.last_state()
}

pub extern "C" fn rust_helper_jmp_reset<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>) {
    let ctx = unsafe { &mut *ctx_ptr };
    ctx.set_last_state(true);
}

pub extern "C" fn jit_helper_true<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>) {
    let ctx = unsafe { &mut *ctx_ptr };
    ctx.set_last_state(true);
}

pub extern "C" fn jit_helper_false<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>) {
    let ctx = unsafe { &mut *ctx_ptr };
    ctx.set_last_state(false);
}
