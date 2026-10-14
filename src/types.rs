//! Stable C layouts shared by the engine adapters and profile codec.
pub type IslesU32 = u32;

pub type IslesFeature = u32;

pub type IslesBoost = u32;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct IslesSettings {
    pub features: IslesU32,
    pub sensitivity_milli: i32,
    pub speed_milli: i32,
    pub invert_y: i32,
    pub pitch_limit: i32,
    pub flight_key: i32,
    pub lighting_key: i32,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub struct IslesProfile {
    pub schema: IslesU32,
    pub profile_id_lo: IslesU32,
    pub profile_id_hi: IslesU32,
    pub settings: IslesSettings,
    pub defeated: [IslesU32; 4],
    pub completed: IslesU32,
    pub god_mode: IslesU32,
    pub penalty_ms: IslesU32,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub struct IslesResources {
    pub health: i32,
    pub max_health: i32,
    pub stamina: i32,
    pub max_stamina: i32,
    pub silver: i32,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub struct IslesActivity {
    pub loaded: i32,
    pub alive: i32,
    pub focused: i32,
    pub menu: i32,
    pub loading: i32,
    pub dialogue: i32,
}

pub type IslesCommand = u32;

pub type IslesPage = u32;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct IslesMenu {
    pub open: i32,
    pub page: i32,
    pub row: i32,
    pub enemy_type: i32,
    pub clock_hour: i32,
    pub previous_buttons: i32,
    pub binding: i32,
    pub clock_base_hour: i32,
    pub clock_minute: i32,
    pub clock_adjusted: i32,
    pub movement_enabled: i32,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub struct IslesRequest {
    pub kind: IslesCommand,
    pub value: i32,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub struct IslesPainter {
    pub context: *mut ::core::ffi::c_void,
    pub text:
        Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, i32, i32, *const i8, i32, i32) -> ()>,
    pub background:
        Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, i32, i32, i32, i32) -> ()>,
    pub slider: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, i32, i32, i32, i32, i32, i32, i32) -> (),
    >,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub struct IslesRepeat {
    pub last: u32,
    pub interval: u32,
    pub active: i32,
    pub target: i32,
}
