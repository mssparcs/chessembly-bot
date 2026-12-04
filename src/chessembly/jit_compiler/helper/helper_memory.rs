pub enum MemoryCode {
    ReadAnchor = 0,
    Read = 1,
    ReadAnd = 2,
    ReadXor = 3,
    ReadOr = 4,
    WriteAnchor = 5,
    Write = 6,
}

use super::{JitContext, Color};

pub extern "C" fn jit_helper_memory<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>, n: i8, code: i8) {
    let ctx = unsafe { &mut *ctx_ptr };
    let index = n.clamp(0, 15) as u8;
    if code == MemoryCode::ReadAnchor as i8 {
        ctx.set_current_position(ctx.get_memory_anchor(index));
    }
    else if code == MemoryCode::WriteAnchor as i8 {
        ctx.set_memory_anchor(index, ctx.current_position());
    }
    else if code == MemoryCode::Read as i8 {
        ctx.set_last_state(ctx.get_memory(index));
    }
    else if code == MemoryCode::ReadAnd as i8 {
        ctx.set_last_state(ctx.get_memory(index) && ctx.last_state());
    }
    else if code == MemoryCode::ReadOr as i8 {
        ctx.set_last_state(ctx.get_memory(index) || ctx.last_state());
    }
    else if code == MemoryCode::ReadXor as i8 {
        ctx.set_last_state(ctx.get_memory(index) != ctx.last_state());
    }
    else if code == MemoryCode::Write as i8 {
        ctx.set_memory(index, ctx.last_state());
    }
}

pub extern "C" fn jit_helper_if_state<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>, name_ptr: *const u8, name_len: usize, packed_args: u64) {
    let ctx = unsafe { &mut *ctx_ptr };
    let board = unsafe { &*ctx.board };
    let state_name = unsafe { std::str::from_utf8(std::slice::from_raw_parts(name_ptr, name_len)).unwrap_or("") };
    
    // 첫 번째 i8 인자에서 비교할 목표 u8 값 추출
    let target_val = (packed_args & 0xFF) as u8;

    let current_register = match board.turn {
        Color::White => &board.board_state.white.register,
        Color::Black => &board.board_state.black.register,
    };

    let current_val = *current_register.get(state_name).unwrap_or(&0);
    ctx.set_last_state(current_val == target_val);
}

pub extern "C" fn jit_helper_set_state<'a, const MACHO: bool, const SIZE: usize>(ctx_ptr: *mut JitContext<'a, MACHO, SIZE>, name_ptr: *const u8, name_len: usize, packed_args: u64) {
    let ctx = unsafe { &mut *ctx_ptr };
    let val = (packed_args & 0xFF) as u8;
    let new_name = unsafe { std::str::from_utf8(std::slice::from_raw_parts(name_ptr, name_len)).unwrap_or("") };

    let len = ctx.state_change_len as usize;

    // 이미 동일한 state_name이 등록되어 있는지 확인 후 갱신
    for i in 0..len {
        let existing_slice = unsafe {
            std::slice::from_raw_parts(ctx.state_change_keys[i], ctx.state_change_key_lens[i] as usize)
        };
        if let Ok(existing_name) = std::str::from_utf8(existing_slice) {
            if existing_name == new_name {
                ctx.state_change_vals[i] = val;
                return;
            }
        }
    }

    // 새로운 상태 변경 내역 추가 (최대 32개 슬롯)
    if len < 32 {
        ctx.state_change_keys[len] = name_ptr;
        ctx.state_change_key_lens[len] = name_len as u64;
        ctx.state_change_vals[len] = val;
        ctx.state_change_len += 1;
    }
}
