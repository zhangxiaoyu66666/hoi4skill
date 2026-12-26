//! Clap owns type checks, repetitions, and option spelling for the twelve
//! public commands. Keep a single adapter into the legacy action handlers.
use crate::args::ArgMap;
use std::path::PathBuf;

pub(super) trait Options: Sized {
    fn collect_into(self, map: &mut ArgMap);

    fn into_options(self) -> ArgMap {
        let mut map = ArgMap::default();
        self.collect_into(&mut map);
        map
    }
}

fn append(map: &mut ArgMap, field: &str, value: String) {
    let key = field.replace('_', "-");
    map.values.insert(key.clone(), value.clone());
    map.value_lists.entry(key).or_default().push(value);
}

#[derive(clap::Args)]
pub(super) struct Inputs {
    #[arg(long)]
    output: Option<PathBuf>,
    #[arg(value_name = "PATH")]
    positionals: Vec<String>,
}

impl Options for Inputs {
    fn collect_into(self, map: &mut ArgMap) {
        map.positionals = self.positionals;
        if let Some(path) = self.output {
            append(map, "output", path.display().to_string());
        }
    }
}

// Each field is declared once. The adapter never rebuilds or reparses argv.
macro_rules! options {
    ($name:ident {
        $(include [$($part:ident : $group:ty),*])?
        $(paths [$($path:ident),*])?
        $(texts [$($text:ident),*])?
        $(counts [$($count:ident),*])?
        $(flags [$($flag:ident),*])?
    }) => {
        #[derive(clap::Args)]
        pub(super) struct $name {
            $($(#[command(flatten)] $part:$group,)*)?
            $($(#[arg(long)] $path:Vec<PathBuf>,)*)?
            $($(#[arg(long,allow_negative_numbers=true)] $text:Vec<String>,)*)?
            $($(#[arg(long)] $count:Option<usize>,)*)?
            $($(#[arg(long,action=clap::ArgAction::Set,require_equals=true,
                num_args=0..=1,default_value="false",default_missing_value="true",
                value_parser=clap::builder::BoolishValueParser::new())]
                $flag:bool,)*)?
        }
        impl Options for $name {
            fn collect_into(self,map:&mut ArgMap){
                $($(self.$part.collect_into(map);)*)?
                $($(for path in self.$path { append(map,stringify!($path),path.display().to_string()); })*)?
                $($(for value in self.$text { append(map,stringify!($text),value); })*)?
                $($(if let Some(value)=self.$count { append(map,stringify!($count),value.to_string()); })*)?
                $($(if self.$flag {map.flags.insert(stringify!($flag).replace('_',"-"));})*)?
            }
        }
    }
}

options!(Project {
    include [inputs:Inputs]
    paths [game_root,mod_root,launcher_dir,mod_path,dependency_mod,dependency_mod_path]
    flags [auto_mod_paths,no_auto_mod_paths,resolve_dependencies]
});
options!(LayerScan {
    counts [max_replaced_files]
    flags [replace_path_diagnostics,no_index_cache]
});
options!(Strict {
    flags [strict_code_index,final_check,require_code_index]
});
options!(TextChecks {
    paths [input,text_source,source_file]
    texts [tag,prefix,sheet,request,expect_text,expect_title]
    flags [check_output,check_output_text]
});
options!(Audit {
    include [inputs:Inputs]
    paths [mod_root,changed,changed_file]
    counts [max_items]
    flags [changed_only]
});
options!(Validation {
    include [project:Project,scan:LayerScan,strict:Strict,alignment:TextChecks]
    paths [baseline,changed,changed_file,changed_list,changed_files,author_report,
        changed_report,author_output,git_root,code_library]
    flags [changed_only,ignore_default_author_report,no_default_author_report,
        from_git,changed_from_git,git,compact_report,project_check,no_print,quiet,no_code_examples]
});

options!(Doctor {
    include [inputs:Inputs]
    paths [root,keep]
    flags [fix,all_tools,force_remove_repo]
});
options!(Scaffold {
    include [inputs:Inputs]
    texts [name,version,supported_version,tags]
    flags [launcher_file]
});
options!(Index {
    include [project:Project,scan:LayerScan]
    counts [max_items,max_sprites]
});
options!(Query {
    include [project:Project,scan:LayerScan]
    paths [library,mod_library]
    texts [symbol,kind,query,system]
    counts [max_results]
});
pub(super) type Schema = Inputs;
options!(ApplyIr {
    include [project:Project,strict:Strict]
    paths [input]
    flags [preserve_idea_ids,dry_run,allow_new_tag]
});
options!(Context {
    include [project:Project]
    paths [input,code_library,code_mod_path,context_contract_output]
    texts [text,tag,prefix,sheet,tree_id,request]
    counts [max_items,max_sprites,max_context_files]
    flags [no_context_contract_sidecar,allow_new_tag]
});
options!(Focus {
    include [project:Project,strict:Strict,alignment:TextChecks]
    texts [tree_id,format]
    flags [dry_run,allow_new_tag]
});
options!(Loc {
    include [audit:Audit]
    paths [input,glossary,report,output_dir,translated_input,translation,translated]
    texts [from,to,set,source,target,note,remove,format,key_prefix,prefix]
    flags [check,include_existing,overwrite,allow_token_mismatch,apply]
});
options!(Gfx {
    include [audit:Audit]
    paths [rename_map,assets]
    texts [prefix,category,rename]
    counts [max_icons]
});
options!(Validate {
    include [validation:Validation]
    paths [repair_context_output,repair_context_markdown_output,repair_context_md_output]
    counts [repair_context_max_items,repair_context_max_examples]
    flags [no_repair_context,skip_repair_context]
});
options!(Repair {
    include [validation:Validation]
    paths [output_dir,error_log,error_log_report,package,boundary_package,edit_context,
        context,copy,hoi4_path,markdown_output,md_output,validation_report,boundary_report,
        logic_audit_report,loc_audit_report,gfx_audit_report,code_mod_path]
    texts [tree_id]
    counts [max_items,max_examples,max_sprites,max_context_files]
    flags [logic_audit,logic,loc_audit,localisation_audit,gfx_audit,asset_audit,allow_new_tag]
});

#[cfg(test)]
mod tests {
    use super::super::{Cli, TopCommand};
    use super::*;
    use clap::{CommandFactory, Parser};

    #[test]
    fn all_public_commands_have_checked_options() {
        Cli::command().debug_assert();
        for cmd in [
            "doctor", "scaffold", "index", "query", "schema", "apply-ir", "context", "focus",
            "loc", "gfx", "validate", "repair",
        ] {
            assert!(
                Cli::try_parse_from(["hoi4skill", cmd, "--definitely-unknown"]).is_err(),
                "{cmd}"
            );
        }
        assert!(Cli::try_parse_from([
            "hoi4skill",
            "validate",
            "--repair-context-max-items",
            "NaN"
        ])
        .is_err());
        assert!(Cli::try_parse_from(["hoi4skill", "index", "--max-items", "-5"]).is_err());
        assert!(Cli::try_parse_from(["hoi4skill", "schema", "--game-root", "bad"]).is_err());
    }

    #[test]
    fn options_preserve_repetitions_boolean_values_and_legacy_routes() {
        let args = [
            "hoi4skill",
            "validate",
            "--quiet=no",
            "--strict-code-index",
            "my mod",
            "--mod-path=a",
            "--mod-path",
            "b",
            "--expect-text",
            "你好",
            "--",
            "-file",
        ];
        let TopCommand::Validate(opts) = Cli::try_parse_from(args).unwrap().command else {
            panic!()
        };
        let map = opts.into_options();
        assert_eq!(map.value_lists["mod-path"], ["a", "b"]);
        assert_eq!(map.values["expect-text"], "你好");
        assert_eq!(map.positionals, ["my mod", "-file"]);
        assert!(map.flags.contains("strict-code-index"));
        assert!(!map.flags.contains("quiet"));
        let args = ["hoi4skill", "parse-event-cards", "--input", "cards.md"];
        let TopCommand::External(ext) = Cli::try_parse_from(args).unwrap().command else {
            panic!()
        };
        assert_eq!(ext, args[1..]);
    }
}
