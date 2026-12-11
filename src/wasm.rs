//! The WebAssembly interface for the web page (web/index.html).
//!
//! One call, [`diagram`], does what the command line does short of running
//! GraphViz: the page renders the DOT itself.

use crate::emit::{self, EmitOptions};
use regex::Regex;
use serde::{Deserialize, Serialize};
use sqlparser::dialect::{
    AnsiDialect, BigQueryDialect, Dialect, DuckDbDialect, GenericDialect, MsSqlDialect,
    MySqlDialect, OracleDialect, PostgreSqlDialect, RedshiftSqlDialect, SQLiteDialect,
    SnowflakeDialect,
};
use wasm_bindgen::prelude::*;

/// The page's controls, as JSON. Missing fields take the CLI's defaults.
#[derive(Deserialize, Default)]
#[serde(default)]
struct Options {
    dialect: String,
    title: String,
    rankdir: String,
    no_types: bool,
    keys_only: bool,
    include: Vec<String>,
    exclude: Vec<String>,
    skip_isolated: bool,
    strip_schema: Vec<String>,
    infer_fks: bool,
}

#[derive(Serialize, Default)]
struct Output {
    /// Set when there is nothing to draw; the other fields may be empty.
    error: Option<String>,
    warnings: Vec<String>,
    tables: usize,
    foreign_keys: usize,
    dot: String,
    mermaid: String,
    plantuml: String,
    json: String,
}

/// Turn `sql` into every text format. `options` is a JSON object (see
/// [`Options`]); the result is a JSON object (see [`Output`]).
#[wasm_bindgen]
pub fn diagram(sql: &str, options: &str) -> String {
    let out = match serde_json::from_str::<Options>(options) {
        Ok(opts) => run(sql, &opts),
        Err(e) => Output {
            error: Some(format!("bad options: {e}")),
            ..Output::default()
        },
    };
    serde_json::to_string(&out).expect("output serializes")
}

/// The sqlparser dialects the page offers, by the CLI's names.
fn dialect(name: &str) -> Option<Box<dyn Dialect>> {
    Some(match name.to_ascii_lowercase().as_str() {
        "" | "generic" => Box::new(GenericDialect {}),
        "ansi" => Box::new(AnsiDialect {}),
        "bigquery" => Box::new(BigQueryDialect {}),
        "duckdb" => Box::new(DuckDbDialect {}),
        "mssql" => Box::new(MsSqlDialect {}),
        "mysql" => Box::new(MySqlDialect {}),
        "oracle" => Box::new(OracleDialect {}),
        "postgres" => Box::new(PostgreSqlDialect {}),
        "redshift" => Box::new(RedshiftSqlDialect {}),
        "snowflake" => Box::new(SnowflakeDialect {}),
        "sqlite" => Box::new(SQLiteDialect {}),
        _ => return None,
    })
}

fn regexes(patterns: &[String], what: &str) -> Result<Vec<Regex>, String> {
    patterns
        .iter()
        .filter(|p| !p.trim().is_empty())
        .map(|p| {
            Regex::new(p.trim()).map_err(|e| format!("bad {what} pattern {p:?}: {e}"))
        })
        .collect()
}

fn run(sql: &str, opts: &Options) -> Output {
    let fail = |error: String| Output {
        error: Some(error),
        ..Output::default()
    };
    let Some(dialect) = dialect(&opts.dialect) else {
        return fail(format!("unknown dialect {:?}", opts.dialect));
    };
    let include = match regexes(&opts.include, "include") {
        Ok(r) => r,
        Err(e) => return fail(e),
    };
    let exclude = match regexes(&opts.exclude, "exclude") {
        Ok(r) => r,
        Err(e) => return fail(e),
    };
    let rankdir = match opts.rankdir.to_ascii_uppercase().as_str() {
        "" => "LR".to_string(),
        r @ ("LR" | "TB" | "RL" | "BT") => r.to_string(),
        r => return fail(format!("unknown rankdir {r:?}")),
    };

    let (mut schema, warnings) =
        crate::schema_from_sql(dialect.as_ref(), [("input", sql)]);
    let mut warnings: Vec<String> = warnings.into_iter().map(|w| w.message).collect();
    if opts.infer_fks {
        schema.infer_foreign_keys();
    }
    let strip: Vec<String> = opts
        .strip_schema
        .iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    for name in schema.strip_schemas(&strip) {
        warnings.push(format!(
            "kept the schema on {name} because another table has the same name"
        ));
    }
    schema.filter(&include, &exclude, opts.skip_isolated);

    if schema.tables.is_empty() {
        return Output {
            error: Some(
                "No tables found. Is the dialect right? See the warnings.".into(),
            ),
            warnings,
            ..Output::default()
        };
    }

    let title = opts.title.trim();
    let emit_opts = EmitOptions {
        title: (!title.is_empty()).then(|| title.to_string()),
        show_types: !opts.no_types,
        keys_only: opts.keys_only,
        rankdir,
    };
    Output {
        error: None,
        warnings,
        tables: schema.tables.iter().filter(|t| !t.stub).count(),
        foreign_keys: schema.foreign_keys.len(),
        dot: emit::dot::emit(&schema, &emit_opts),
        mermaid: emit::mermaid::emit(&schema, &emit_opts),
        plantuml: emit::plantuml::emit(&schema, &emit_opts),
        json: serde_json::to_string_pretty(&schema).expect("schema serializes") + "\n",
    }
}
