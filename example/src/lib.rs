use abi_stable::{rstr, std_types::{RStr, RString}};
use core3::interface::{PluginDeclaration, PluginVTable, PluginHandle, PLUGIN_ABI_VERSION};

struct MyPlugin {
    counter: u64,
}

extern "C" fn create() -> PluginHandle {
    let plugin = MyPlugin { counter: 0 };
    Box::into_raw(Box::new(plugin)) as PluginHandle
}

extern "C" fn execute(handle: PluginHandle, input: RString) -> RString {
    let plugin = unsafe { &mut *(handle as *mut MyPlugin) };
    plugin.counter += 1;
    RString::from(format!("Plugin call #{}: {}", plugin.counter, input))
}

extern "C" fn destroy(handle: PluginHandle) {
    if handle.is_null() {
        return;
    }
    unsafe {
        drop(Box::from_raw(handle as *mut MyPlugin));
    }
}

extern "C" fn name(handle: PluginHandle) -> RString {
    let plugin = unsafe { &*(handle as *mut MyPlugin) };
    RString::from(format!("MyPlugin(counter={})", plugin.counter))
}

#[unsafe(no_mangle)]
pub static PLUGIN_DECLARATION: PluginDeclaration = PluginDeclaration {
    abi_version: PLUGIN_ABI_VERSION,
    name:   rstr!("my_plugin"),
    vtable: PluginVTable {
        create,
        execute,
        destroy,
        name,
    },
};
