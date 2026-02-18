use abi_stable::std_types::{RStr, RString};

/// Opaque handle for a plugin instance.
pub type PluginHandle = *mut ();

/// C-ABI vtable for one plugin type.
#[repr(C)]
pub struct PluginVTable {
    pub create:  extern "C" fn() -> PluginHandle,
    pub execute: extern "C" fn(PluginHandle, RString) -> RString,
    pub destroy: extern "C" fn(PluginHandle),
    pub name:    extern "C" fn(PluginHandle) -> RString,
}

/// Single exported symbol per plugin library.
#[repr(C)]
pub struct PluginDeclaration {
    pub abi_version: u32,        // manual ABI guard
    pub name:        RStr<'static>,    // plugin name
    pub vtable:      PluginVTable,
}

pub const PLUGIN_ABI_VERSION: u32 = 1;
