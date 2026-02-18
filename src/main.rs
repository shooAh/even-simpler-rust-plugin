use std::path::Path;
use abi_stable::std_types::RString;
use core3::interface::{PluginDeclaration, PluginVTable, PluginHandle, PLUGIN_ABI_VERSION};
use dlopen2::wrapper::{Container, WrapperApi};

/// Struct describing the symbols we want from the plugin.
/// `#[derive(WrapperApi)]` auto-loads them from the library.
#[derive(WrapperApi)]
struct RawPluginApi<'a> {
    PLUGIN_DECLARATION: &'a PluginDeclaration,
}

/// Safe-ish wrapper tying instance + vtable + library lifetime.
struct LoadedPlugin<'lib> {
    api:   Container<RawPluginApi<'lib>>, // owns the Library handle
    inst:  PluginHandle,
}

impl<'lib> LoadedPlugin<'lib> {
    unsafe fn load(path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        // Load library + symbols in one go
        let api: Container<RawPluginApi> = Container::load(path)?;

        let decl = api.PLUGIN_DECLARATION();

        // Manual ABI guard
        if decl.abi_version != PLUGIN_ABI_VERSION {
            return Err(format!(
                "ABI mismatch: host={}, plugin={}",
                PLUGIN_ABI_VERSION,
                decl.abi_version
            ).into());
        }

        let inst = (decl.vtable.create)();

        Ok(LoadedPlugin { api, inst })
    }

    fn name(&self) -> RString {
        let decl = self.api.PLUGIN_DECLARATION();
        (decl.vtable.name)(self.inst)
    }

    fn execute(&self, input: RString) -> RString {
        let decl = self.api.PLUGIN_DECLARATION();
        (decl.vtable.execute)(self.inst, input)
    }
}

impl<'lib> Drop for LoadedPlugin<'lib> {
    fn drop(&mut self) {
        let decl = self.api.PLUGIN_DECLARATION();
        (decl.vtable.destroy)(self.inst);
        // Then `self.api` (Container) drops, closing the library safely.
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = Path::new("target/debug/libexample.so"); // or .dll / .dylib

    let plugin = unsafe { LoadedPlugin::load(path)? };

    println!("Loaded plugin: {}", plugin.name());
    let res = plugin.execute(RString::from("hello from host"));
    println!("Result: {}", res);
    let res = plugin.execute(RString::from("hello from host"));
    println!("Result: {}", res);
    let res = plugin.execute(RString::from("hello from host"));
    println!("Result: {}", res);

    // Dropping `plugin`:
    // 1. calls destroy(instance)
    // 2. drops Container => unloads library
    Ok(())
}
