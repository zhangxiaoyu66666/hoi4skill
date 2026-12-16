use crate::*;

pub(crate) fn cmd_core_ir_contract(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let json = core_ir_contract_json();
    write_or_print(&json, value(&map, "output"))?;
    Ok(())
}
