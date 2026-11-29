//! Positional-tuple application — `f(p)` where `p : type.array{elements}`
//! (`***`/`&&&` products) spreads across a multi-param `(a, b) ~>` arrow's
//! domains, matching the evaluator's pair/array spreading (myco follow-up
//! to the `type.product`/`type.fanout` tuple typing).
//!
//! Same harness as `parity.rs`: lex → Pratt parse (no desugar) →
//! `NbeTypecheckEngine` over `TreeWalkEngine`.

use handl_language::{LangError, Language};
use hnl_exec_tree_walk::TreeWalkEngine;
use hnl_tool_lex_pattern::lex as lex_src;
use hnl_tool_parse::{ParserEngine, ParserRequest};
use hnl_tool_parse_pratt::PrattEngine;
use hnl_tool_typecheck::{TypecheckEngine, TypecheckRequest};
use hnl_tool_typecheck_nbe::NbeTypecheckEngine;
use serde_json::Value;

fn lang() -> Language {
    let kit = handl_kit_data_prelude::assemble().expect("canonical assembly");
    kit.lang().clone()
}

fn tc(src: &str) -> Value {
    let lang = lang();
    let tokens = lex_src(&lang, src).expect("lex");
    let pratt = PrattEngine::new();
    let ast = pratt
        .parse(&lang, &ParserRequest::new(tokens))
        .expect("parse");
    let nbe = NbeTypecheckEngine::new(Box::new(TreeWalkEngine::new()));
    nbe.typecheck(&lang, &TypecheckRequest::new(ast))
        .expect("typecheck")
        .typ
}

fn tc_err(src: &str) -> LangError {
    let lang = lang();
    let tokens = match lex_src(&lang, src) {
        Ok(t) => t,
        Err(e) => return e,
    };
    let pratt = PrattEngine::new();
    let ast = match pratt.parse(&lang, &ParserRequest::new(tokens)) {
        Ok(a) => a,
        Err(e) => return e,
    };
    let nbe = NbeTypecheckEngine::new(Box::new(TreeWalkEngine::new()));
    nbe.typecheck(&lang, &TypecheckRequest::new(ast))
        .expect_err("expected a typecheck/parse/lex error")
}

/// `f := (a, b) ~> a + b; f(1 *** 2)` — a single product argument is a
/// whole application: both domains bind and the result is the body type.
#[test]
fn product_arg_applies_whole_tuple() {
    let ty = tc("do { f := (a, b) ~> a + b; f(1 *** 2) }");
    assert_eq!(ty["__tag__"], "type.number", "got {ty}");
}

/// `f(p)` through a `let`-bound product — same whole-application rule.
#[test]
fn bound_product_arg_applies_whole_tuple() {
    let ty = tc("do { f := (a, b) ~> a + b; p := 3 &&& 4; f(p) }");
    assert_eq!(ty["__tag__"], "type.number", "got {ty}");
}

/// Heterogeneous products distribute element-wise: `(a, b) ~> a` on
/// `[Number, Str]` yields `Number`.
#[test]
fn heterogeneous_product_distributes() {
    let ty = tc("do { g := (a, b) ~> a; g(1 *** \"s\") }");
    assert_eq!(ty["__tag__"], "type.number", "got {ty}");
}

/// Per-argument application is unchanged: `f(1, 2)` still checks each
/// argument against the next domain.
#[test]
fn positional_args_still_check_per_domain() {
    let ty = tc("do { f := (a, b) ~> a + b; f(1, 2) }");
    assert_eq!(ty["__tag__"], "type.number", "got {ty}");
}

/// A product whose element types violate a domain is still rejected:
/// `(a, b) ~> a + b` on `[Number, Str]` cannot unify `Str` with `Number`.
#[test]
fn mismatched_product_element_is_rejected() {
    let err = tc_err("do { h := (a, b) ~> a + b; h(1 *** \"s\") }");
    assert!(
        err.to_string().contains("unify") || err.to_string().contains("mismatch"),
        "unexpected error: {err}"
    );
}
