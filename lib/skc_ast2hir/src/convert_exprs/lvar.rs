use shiika_ast::*;
use shiika_core::ty::*;
use skc_hir::*;

/// Result of looking up a lvar
#[derive(Debug)]
pub(super) struct LVarInfo {
    pub ty: TermTy,
    /// true if the type is given explicitly (type annotation or parameter type)
    /// and therefore must not be changed on reassignment
    pub annotated: bool,
    pub detail: LVarDetail,
    /// The position of this lvar in the source text
    pub locs: LocationSpan,
}
#[derive(Debug)]
pub(super) enum LVarDetail {
    /// Found in the current scope
    CurrentScope { name: String },
    /// Found in the current method/lambda argument
    Argument { idx: usize, is_lambda: bool },
    /// Found in the current method/lambda argument but has default expr
    /// Therefore allocated on the stack and referred by name
    OmittableArgument { name: String },
    /// Found in outer scope
    OuterScope {
        /// Index of the lvar in `captures`
        cidx: usize,
        readonly: bool,
    },
    /// Same as `OuterScope` but `cidx` is not yet resolved.
    OuterScope_ { readonly: bool },
}

impl LVarInfo {
    /// Returns HirExpression to refer this lvar
    pub fn ref_expr(self) -> HirExpression {
        match self.detail {
            LVarDetail::CurrentScope { name } => Hir::lvar_ref(self.ty, name, self.locs),
            LVarDetail::Argument { idx, is_lambda } => {
                Hir::arg_ref(self.ty, idx, is_lambda, self.locs)
            }
            LVarDetail::OmittableArgument { name } => Hir::lvar_ref(self.ty, name, self.locs),
            LVarDetail::OuterScope { cidx, readonly } => {
                Hir::lambda_capture_ref(self.ty, cidx, readonly, self.locs)
            }
            LVarDetail::OuterScope_ { .. } => panic!("[BUG] OuterScope_ leak"),
        }
    }

    /// Returns HirExpression to update this lvar
    pub fn assign_expr(self, expr: HirExpression) -> HirExpression {
        match self.detail {
            LVarDetail::CurrentScope { name, .. } => Hir::lvar_assign(name, expr, self.locs),
            LVarDetail::Argument { .. } | LVarDetail::OmittableArgument { .. } => {
                panic!("[BUG] Cannot reassign argument")
            }
            LVarDetail::OuterScope { cidx, .. } => Hir::lambda_capture_write(cidx, expr, self.locs),
            LVarDetail::OuterScope_ { .. } => panic!("[BUG] OuterScope_ leak"),
        }
    }

    /// Set `cidx` with the given value
    pub fn set_cidx(&mut self, cidx: usize) {
        match self.detail {
            LVarDetail::OuterScope_ { readonly } => {
                self.detail = LVarDetail::OuterScope { cidx, readonly }
            }
            _ => panic!("[BUG] Not LVarDetail::OuterScope_"),
        }
    }
}
