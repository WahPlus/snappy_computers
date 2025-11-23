use mlua::Value;
use mlua::prelude::*;

fn main() -> LuaResult<()> {
    let lua_vm = Lua::new();
    let original_globals = lua_vm.globals();

    for pair in original_globals.pairs::<Value, Value>() {
        let (key, value) = pair?;
        println!("{} = {}", key.to_string()?, value.to_string()?)
    }

    // Initializing globals
    let new_globals = lua_vm.create_table();
    new_globals.set("_G", new_globals);

    Ok(())
}
