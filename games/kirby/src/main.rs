//! Kirby's Return to Dreamland (SUKE01) on the engine. The disc carries the game's link map
//! (files/iuk.MAP): every address is by its name there.

use sb4_host::{Code, Port};
use sb4_hw::GuestOs;

// The two addresses of game.cfg: the hooks os_save_context and os_init_context.
sb4_host::os_hooks!(save_context: orig_fn_8001d570, init_context: orig_fn_8001d770);

// The Wii Remotes: the KPAD of Galaxy 2 and Donkey Kong (channels of 1672 bytes, records of 240).
sb4_host::pad_hooks!(probe: orig_fn_80057530, get_info_async: orig_fn_800578b0, control_motor: orig_fn_80057ad0);

static PADS: sb4_host::pad::PadLibrary = sb4_host::pad::PadLibrary {
    kpad_channel0: 0x8080_d088,                         // inside_kpads
    kpad_channel_size: 1672,
    connect_callback: sb4_host::pad::Callback::Kpad(0x63C),
    repeat: 0x5EC,
    status_size: 0xF0,
    wpad_blocks: 0x8080_6ed0,                           // __rvl_p_wpadcb
    extension_callback: 0x8E4,
    motor_enabled: Some(0x808c_1a50),                   // _wpadRumbleFlag
    remote_idle: Some(0x808c_15f4),                     // __VIDimmingFlag_RF_IDLE
    nunchuk: false,
    speaker: None,
    wheel: false,
};

struct Game;

impl Port for Game {
    fn title(&self) -> &str {
        "Kirby's Return to Dreamland"
    }

    fn code(&self) -> Code {
        Code {
            game_id: sb4_code::GAME_ID,
            entry_point: sb4_code::ENTRY_POINT,
            functions: &sb4_code::FUNCTIONS,
            code: &sb4_code::CODE,
            noreturn: &sb4_code::NORETURN,
            idle: &sb4_code::IDLE,
            modules: &sb4_code::MODULE_TEXT,
            pokes: &sb4_code::MODULE_POKES,
            intro: &sb4_code::INTRO,
        }
    }

    fn guest_os(&self) -> GuestOs {
        // __OSDispatchInterrupt and DecrementerExceptionCallback.
        GuestOs { dispatch_interrupt: 0x8002_1e90, decrementer_callback: 0x8001_bf80 }
    }

    fn commit(&self) -> Option<&'static str> {
        None
    }

    fn pads(&self) -> Option<&'static sb4_host::pad::PadLibrary> {
        Some(&PADS)
    }
}

fn main() -> std::process::ExitCode {
    sb4_host::run(&Game)
}
