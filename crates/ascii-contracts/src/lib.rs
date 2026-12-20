//! Design-by-contract attributes for ascii-world-simulator.
//!
//! ```ignore
//! use ascii_contracts::{ensures, requires};
//!
//! #[requires(len >= 2)]
//! #[ensures(|r: &usize| *r < len)]
//! fn ramp_index(v: f32, len: usize) -> usize { /* ... */ }
//! ```
//!
//! * `#[requires(cond)]` — a precondition over the arguments. It is the caller's
//!   obligation. A violation is a bug in the caller.
//! * `#[ensures(|result: &T| cond)]` — a postcondition over the return value and
//!   the arguments. `old(expr)` inside it refers to the value of `expr` on entry.
//!   It is the function's obligation. A violation is a bug in the function.
//!
//! Each attribute does three things:
//! 1. In debug builds (every `cargo test` run) it checks the condition at runtime
//!    and panics with `contract violation: ...` naming the condition and function.
//! 2. Under `cfg(kani)` it also emits the equivalent `kani::requires` /
//!    `kani::ensures` attribute so `cargo kani` can prove the contract for all
//!    inputs, not just the ones tests happen to try.
//! 3. It is plain, greppable text that `cargo xtask lock` records in
//!    `contracts.lock`. Changing or deleting a contract changes the lock, and the
//!    lock can only change with the code owner's review.
//!
//! Release builds compile the runtime checks out.
//!
//! Restrictions: postconditions may only read arguments that the body does not
//! move, and functions returning `impl Trait` or borrowed references should not
//! carry an `ensures`.

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::{ToTokens, format_ident, quote};
use syn::visit_mut::VisitMut;
use syn::{Expr, ExprClosure, ItemFn, ReturnType, parse_macro_input, parse_quote};

/// Precondition: `#[requires(<bool expression over the arguments>)]`.
#[proc_macro_attribute]
pub fn requires(attr: TokenStream, item: TokenStream) -> TokenStream {
    let cond = parse_macro_input!(attr as Expr);
    let mut func = parse_macro_input!(item as ItemFn);
    let text = normalise(&cond.to_token_stream());
    let name = func.sig.ident.to_string();
    let stmts = &func.block.stmts;

    let checked: syn::Block = parse_quote!({
        #[cfg(debug_assertions)]
        let () = {
            if !(#cond) {
                ::core::panic!(
                    "contract violation: precondition `{}` of `{}` failed",
                    #text,
                    #name
                );
            }
        };
        #(#stmts)*
    });
    *func.block = checked;

    quote!(
        #[cfg_attr(kani, kani::requires(#cond))]
        #func
    )
    .into()
}

/// Postcondition: `#[ensures(|result: &T| <bool expression>)]`.
///
/// `old(expr)` inside the closure body is the value of `expr` captured on entry
/// (it must implement `Clone`).
#[proc_macro_attribute]
pub fn ensures(attr: TokenStream, item: TokenStream) -> TokenStream {
    let closure = parse_macro_input!(attr as ExprClosure);
    let mut func = parse_macro_input!(item as ItemFn);
    let text = normalise(&closure.to_token_stream());
    let name = func.sig.ident.to_string();

    // Replace every `old(e)` with a variable captured before the body runs.
    let mut runtime_closure = closure.clone();
    let mut olds = OldCollector::default();
    olds.visit_expr_mut(&mut runtime_closure.body);
    let old_lets = olds.captured.iter().enumerate().map(|(i, e)| {
        let ident = format_ident!("__contract_old_{}", i);
        quote!(#[cfg(debug_assertions)] let #ident = ::core::clone::Clone::clone(&(#e));)
    });

    let annotate = match &func.sig.output {
        ReturnType::Default => Some(quote!(())),
        ReturnType::Type(_, ty) => {
            let s = ty.to_token_stream().to_string();
            if s.contains("impl ") { None } else { Some(ty.to_token_stream()) }
        }
    };
    let body = &func.block;
    let result_let = match annotate {
        Some(ty) => quote!(let __contract_result: #ty = (|| -> #ty #body)();),
        None => quote!(let __contract_result = (|| #body)();),
    };

    let checked: syn::Block = parse_quote!({
        #(#old_lets)*
        #result_let
        #[cfg(debug_assertions)]
        let () = {
            fn __contract_post<T, F: FnOnce(&T) -> bool>(r: &T, f: F) -> bool {
                f(r)
            }
            if !__contract_post(&__contract_result, #runtime_closure) {
                ::core::panic!(
                    "contract violation: postcondition `{}` of `{}` failed",
                    #text,
                    #name
                );
            }
        };
        __contract_result
    });
    *func.block = checked;

    quote!(
        #[cfg_attr(kani, kani::ensures(#closure))]
        #func
    )
    .into()
}

#[derive(Default)]
struct OldCollector {
    captured: Vec<Expr>,
}

impl VisitMut for OldCollector {
    fn visit_expr_mut(&mut self, expr: &mut Expr) {
        if let Expr::Call(call) = expr
            && let Expr::Path(p) = &*call.func
            && p.path.is_ident("old")
            && call.args.len() == 1
        {
            let inner = call.args[0].clone();
            let ident = format_ident!("__contract_old_{}", self.captured.len());
            self.captured.push(inner);
            *expr = parse_quote!(#ident);
            return;
        }
        syn::visit_mut::visit_expr_mut(self, expr);
    }
}

/// Collapse whitespace so messages and the lock file are stable.
fn normalise(tokens: &TokenStream2) -> String {
    tokens.to_string().split_whitespace().collect::<Vec<_>>().join(" ")
}
