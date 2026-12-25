pub mod block;
mod lvar;
mod method_call;
pub mod params;
use crate::class_dict::ClassDict;
use crate::error;
use crate::hir_maker::extract_lvars;
use crate::hir_maker::HirMaker;
use crate::hir_maker_context::*;
use crate::pattern_match;
use crate::type_system::type_checking;
use anyhow::Result;
use lvar::{LVarDetail, LVarInfo};
use shiika_ast::Token;
use shiika_ast::*;
use shiika_core::{names::*, ty, ty::*};
use skc_hir::*;

impl<'hir_maker> HirMaker<'hir_maker> {
    pub(super) fn convert_exprs(&mut self, exprs: &[AstExpression]) -> Result<HirExpression> {
        let hir_exprs = exprs
            .iter()
            .map(|expr| self.convert_expr(expr))
            .collect::<Result<Vec<_>, _>>()?;

        Ok(Hir::expressions(hir_exprs))
    }

    pub(super) fn convert_expr(&mut self, expr: &AstExpression) -> Result<HirExpression> {
        // Debug helper: print the expr under processing
        //println!(
        //    "{}",
        //    skc_error::build_report("-".to_string(), &expr.locs, |r, locs_span| {
        //        r.with_label(skc_error::Label::new(locs_span).with_message(""))
        //    })
        //);
        match &expr.body {
            AstExpressionBody::LogicalNot { expr: arg_expr } => {
                self.convert_logical_not(arg_expr, &expr.locs)
            }
            AstExpressionBody::LogicalAnd { left, right } => {
                self.convert_logical_and(left, right, &expr.locs)
            }
            AstExpressionBody::LogicalOr { left, right } => {
                self.convert_logical_or(left, right, &expr.locs)
            }
            AstExpressionBody::If {
                cond_expr,
                then_exprs,
                else_exprs,
            } => self.convert_if_expr(cond_expr, then_exprs, else_exprs, &expr.locs),

            AstExpressionBody::Match { cond_expr, clauses } => {
                self.convert_match_expr(cond_expr, clauses, &expr.locs)
            }

            AstExpressionBody::While {
                cond_expr,
                body_exprs,
            } => self.convert_while_expr(cond_expr, body_exprs, &expr.locs),

            AstExpressionBody::Break { arg } => self.convert_break_expr(arg, &expr.locs),

            AstExpressionBody::Return { arg } => self.convert_return_expr(arg, &expr.locs),

            AstExpressionBody::LVarDecl {
                name,
                opt_typ,
                rhs,
                readonly,
            } => self.convert_lvar_decl(name, opt_typ, rhs, readonly, &expr.locs),

            AstExpressionBody::LVarAssign { name, rhs } => {
                self.convert_lvar_assign(name, rhs, &expr.locs)
            }

            AstExpressionBody::IVarDecl {
                name,
                opt_typ,
                rhs,
                readonly,
            } => self.convert_ivar_decl(name, opt_typ, rhs, readonly, &expr.locs),

            AstExpressionBody::IVarAssign { name, rhs } => {
                self.convert_ivar_assign(name, rhs, &expr.locs)
            }

            AstExpressionBody::ConstAssign { names, rhs } => {
                self.convert_const_assign(names, rhs, &expr.locs)
            }

            AstExpressionBody::MethodCall(AstMethodCall {
                receiver_expr,
                method_name,
                args,
                type_args,
                ..
            }) => method_call::convert_method_call(
                self,
                receiver_expr,
                method_name,
                args,
                type_args,
                &expr.locs,
            ),

            AstExpressionBody::LambdaInvocation { fn_expr, args } => {
                let hir_fn_expr = self.convert_expr(fn_expr)?;
                method_call::convert_lambda_invocation(self, hir_fn_expr, args, &expr.locs)
            }

            AstExpressionBody::LambdaExpr {
                params,
                exprs,
                is_fn,
            } => self.convert_lambda_expr(params, exprs, is_fn, &expr.locs),

            // Note: there is no `AstExpressionBody::LVarRef` because it is included in this.
            AstExpressionBody::BareName(name) => self.convert_bare_name(name, &expr.locs),

            AstExpressionBody::IVarRef(name) => self.convert_ivar_ref(name, &expr.locs),

            AstExpressionBody::CapitalizedName(names) => {
                self.convert_capitalized_name(names, &expr.locs)
            }

            AstExpressionBody::SpecializeExpression { base_name, args } => {
                self.convert_specialize_expr(base_name, args, &expr.locs)
            }

            AstExpressionBody::PseudoVariable(token) => {
                self.convert_pseudo_variable(token, &expr.locs)
            }

            AstExpressionBody::ArrayLiteral(exprs) => self.convert_array_literal(exprs, &expr.locs),

            AstExpressionBody::FloatLiteral { value } => {
                Ok(Hir::float_literal(*value, expr.locs.clone()))
            }

            AstExpressionBody::DecimalLiteral { value } => {
                Ok(Hir::decimal_literal(*value, expr.locs.clone()))
            }

            AstExpressionBody::StringLiteral { content } => {
                Ok(self.convert_string_literal(content, &expr.locs))
            } //x => panic!("TODO: {:?}", x)
        }
    }

    fn convert_logical_not(
        &mut self,
        expr: &AstExpression,
        locs: &LocationSpan,
    ) -> Result<HirExpression> {
        let expr_hir = self.convert_expr(expr)?;
        type_checking::check_logical_operator_ty(&expr_hir.ty, "argument of logical not")?;
        Ok(Hir::logical_not(expr_hir, locs.clone()))
    }

    fn convert_logical_and(
        &mut self,
        left: &AstExpression,
        right: &AstExpression,
        locs: &LocationSpan,
    ) -> Result<HirExpression> {
        let left_hir = self.convert_expr(left)?;
        let right_hir = self.convert_expr(right)?;
        type_checking::check_logical_operator_ty(&left_hir.ty, "lhs of logical and")?;
        type_checking::check_logical_operator_ty(&right_hir.ty, "rhs of logical and")?;
        Ok(Hir::logical_and(left_hir, right_hir, locs.clone()))
    }

    fn convert_logical_or(
        &mut self,
        left: &AstExpression,
        right: &AstExpression,
        locs: &LocationSpan,
    ) -> Result<HirExpression> {
        let left_hir = self.convert_expr(left)?;
        let right_hir = self.convert_expr(right)?;
        type_checking::check_logical_operator_ty(&left_hir.ty, "lhs of logical or")?;
        type_checking::check_logical_operator_ty(&right_hir.ty, "rhs of logical or")?;
        Ok(Hir::logical_or(left_hir, right_hir, locs.clone()))
    }

    fn convert_if_expr(
        &mut self,
        cond_expr: &AstExpression,
        then_exprs: &[AstExpression],
        else_exprs: &Option<Vec<AstExpression>>,
        locs: &LocationSpan,
    ) -> Result<HirExpression> {
        let cond_hir = self.convert_expr(cond_expr)?;
        type_checking::check_condition_ty(&cond_hir.ty, "if")?;

        let mut if_ctxs = vec![];

        self.ctx_stack.push(HirMakerContext::if_ctx());
        let mut then_hirs = self.convert_exprs(then_exprs)?;
        if_ctxs.push(self.ctx_stack.pop_if_ctx());
        self.ctx_stack.push(HirMakerContext::if_ctx());

        let mut else_hirs = match else_exprs {
            Some(exprs) => self.convert_exprs(exprs)?,
            None => Hir::expressions(vec![]),
        };
        let else_ctx = self.ctx_stack.pop_if_ctx();
        if_ctxs.push(else_ctx);

        let if_ty = if then_hirs.ty.is_never_type() {
            else_hirs.ty.clone()
        } else if else_hirs.ty.is_never_type() {
            then_hirs.ty.clone()
        } else if then_hirs.ty.is_void_type() {
            else_hirs = else_hirs.voidify();
            ty::raw("Void")
        } else if else_hirs.ty.is_void_type() {
            then_hirs = then_hirs.voidify();
            ty::raw("Void")
        } else {
            let ty = type_checking::check_if_body_ty(
                &self.class_dict,
                &then_hirs.ty,
                then_hirs.locs.clone(),
                &else_hirs.ty,
                else_hirs.locs.clone(),
            )?;
            if !then_hirs.ty.equals_to(&ty) {
                then_hirs = Hir::bit_cast(ty.clone(), then_hirs);
            }
            if !else_hirs.ty.equals_to(&ty) {
                else_hirs = Hir::bit_cast(ty.clone(), else_hirs);
            }
            ty
        };

        let lvars = if_ctxs
            .iter()
            .flat_map(|if_ctx| {
                if_ctx.lvars.iter().fold(vec![], |mut init, (key, value)| {
                    let hirlvar = HirLVar {
                        name: key.clone(),
                        ty: value.ty.clone(),
                        captured: value.captured,
                    };
                    init.push(hirlvar);
                    init
                })
            })
            .collect::<Vec<_>>();

        Ok(Hir::if_expression(
            if_ty,
            cond_hir,
            then_hirs,
            else_hirs,
            lvars,
            locs.clone(),
        ))
    }

    fn convert_match_expr(
        &mut self,
        cond_expr: &AstExpression,
        clauses: &[AstMatchClause],
        _locs: &LocationSpan,
    ) -> Result<HirExpression> {
        pattern_match::convert_match_expr(self, cond_expr, clauses)
    }

    fn convert_while_expr(
        &mut self,
        cond_expr: &AstExpression,
        body_exprs: &[AstExpression],
        locs: &LocationSpan,
    ) -> Result<HirExpression> {
        let cond_hir = self.convert_expr(cond_expr)?;
        type_checking::check_condition_ty(&cond_hir.ty, "while")?;

        self.ctx_stack.push(HirMakerContext::while_ctx());
        let body_hirs = self.convert_exprs(body_exprs)?;

        let lvars = Vec::from_iter(self.ctx_stack.pop_while_ctx().lvars.iter().map(
            |(key, value)| HirLVar {
                name: key.clone(),
                ty: value.ty.clone(),
                captured: value.captured,
            },
        ));

        Ok(Hir::while_expression(
            cond_hir,
            body_hirs,
            lvars,
            locs.clone(),
        ))
    }

    fn convert_break_expr(
        &mut self,
        arg: &Option<Box<AstExpression>>,
        locs: &LocationSpan,
    ) -> Result<HirExpression> {
        let from;
        match self.ctx_stack.loop_ctx_mut() {
            Some(HirMakerContext::Lambda(lambda_ctx)) => {
                if lambda_ctx.is_fn {
                    // `break x` escapes from the enclosing `fn(){ }` with the
                    // value `x` (or `Void` when omitted).
                    from = HirBreakFrom::Fn;
                } else {
                    if arg.is_some() {
                        return Err(error::program_error(
                            "`break' in a block cannot take a value",
                        ));
                    }
                    // OK for now. This `break` still may be invalid
                    // (eg. `ary.map{ break }`) but it cannot be checked here
                    lambda_ctx.has_break = true;
                    from = HirBreakFrom::Block;
                }
            }
            Some(HirMakerContext::While(_)) => {
                if arg.is_some() {
                    return Err(error::program_error(
                        "`break' in a while loop cannot take a value",
                    ));
                }
                from = HirBreakFrom::While;
            }
            _ => {
                return Err(error::program_error("`break' outside a loop"));
            }
        }
        let arg_expr = if matches!(from, HirBreakFrom::Fn) {
            let hir = if let Some(x) = arg {
                self.convert_expr(x)?
            } else {
                Hir::const_ref(
                    ty::raw("Void"),
                    toplevel_const("Void"),
                    LocationSpan::todo(),
                )
            };
            // Record the value's type so that `convert_lambda_expr` can fold it
            // into the fn's return type (and reject incompatible `break`s).
            if let Some(HirMakerContext::Lambda(lambda_ctx)) = self.ctx_stack.loop_ctx_mut() {
                lambda_ctx.break_tys.push((hir.ty.clone(), locs.clone()));
            }
            Some(hir)
        } else {
            None
        };
        Ok(Hir::break_expression(from, arg_expr, locs.clone()))
    }

    fn convert_return_expr(
        &mut self,
        arg: &Option<Box<AstExpression>>,
        locs: &LocationSpan,
    ) -> Result<HirExpression> {
        let from = self._validate_return()?;
        let arg_expr = if let Some(x) = arg {
            self.convert_expr(x)?
        } else {
            Hir::const_ref(
                ty::raw("Void"),
                toplevel_const("Void"),
                LocationSpan::todo(),
            )
        };
        let merge_ty = self._validate_return_type(&arg_expr.ty, locs)?;
        let cast = Hir::bit_cast(merge_ty, arg_expr);
        Ok(Hir::return_expression(from, cast, locs.clone()))
    }

    /// Check if `return' is valid in the current context
    fn _validate_return(&self) -> Result<HirReturnFrom> {
        if let Some(lambda_ctx) = self.ctx_stack.lambda_ctx() {
            if lambda_ctx.is_fn {
                Err(error::program_error(
                    "`return' inside a fn is not allowed; use `break' to escape from the fn",
                ))
            } else if self.ctx_stack.method_ctx().is_some() {
                Err(error::program_error(
                    "`return' in a block is not supported (#266)",
                ))
                //Ok(HirReturnFrom::Block)
            } else {
                Err(error::program_error("`return' outside a loop"))
            }
        } else if self.ctx_stack.method_ctx().is_some() {
            Ok(HirReturnFrom::Method)
        } else {
            Err(error::program_error("`return' outside a loop"))
        }
    }

    /// Check if the argument of `return' is valid
    pub fn _validate_return_type(&self, arg_ty: &TermTy, locs: &LocationSpan) -> Result<TermTy> {
        if self.ctx_stack.lambda_ctx().is_some() {
            // TODO: check arg_ty matches to fn's return type
            Ok(arg_ty.clone())
        } else if let Some(method_ctx) = &self.ctx_stack.method_ctx() {
            type_checking::check_return_arg_type(
                &self.class_dict,
                arg_ty,
                &method_ctx.signature,
                locs,
            )?;
            Ok(method_ctx.signature.ret_ty.clone())
        } else {
            Err(error::program_error("`return' outside a method"))
        }
    }

    /// Local variable declaration
    /// `let a = ...` or `var a = ...`
    fn convert_lvar_decl(
        &mut self,
        name: &str,
        opt_typ: &Option<UnresolvedTypeName>,
        rhs: &AstExpression,
        readonly: &bool,
        locs: &LocationSpan,
    ) -> Result<HirExpression> {
        if self._lookup_var(name, locs.clone())?.is_some() {
            return Err(error::lvar_redeclaration(name, locs));
        }
        let mut expr = self.convert_expr(rhs)?;
        if let Some(typ) = opt_typ {
            // Has type annotation (`var a: Maybe<Int> = None`)
            let ty = self.resolve_var_type_annotation(typ)?;
            if !self
                .class_dict
                .conforms(&expr.ty, &self.ctx_stack.apply_when(&ty))
            {
                return Err(error::type_error(&format!(
                    "local variable `{}' is declared as {:?} but tried to assign a {:?}",
                    name, ty, expr.ty
                )));
            }
            if expr.ty != ty {
                expr = Hir::bit_cast(ty.clone(), expr);
            }
            self.ctx_stack.declare_lvar_(name, ty, *readonly, true);
        } else {
            self.ctx_stack
                .declare_lvar(name, expr.ty.clone(), *readonly);
        }
        Ok(Hir::lvar_decl(
            name.to_string(),
            expr,
            *readonly,
            locs.clone(),
        ))
    }

    /// Local variable reassignment (`a = ...`)
    fn convert_lvar_assign(
        &mut self,
        name: &str,
        rhs: &AstExpression,
        locs: &LocationSpan,
    ) -> Result<HirExpression> {
        let expr = self.convert_expr(rhs)?;
        if let (Some(mut lvar_info), opt_cidx) = self._find_var(name, locs.clone(), true)? {
            if lvar_info.annotated {
                // The type is fixed by the type annotation
                if !self
                    .class_dict
                    .conforms(&expr.ty, &self.ctx_stack.apply_when(&lvar_info.ty))
                {
                    return Err(type_checking::invalid_reassign_error(
                        &lvar_info.ty,
                        &expr.ty,
                        name,
                    ));
                }
            } else if lvar_info.ty != expr.ty {
                if let Some(t) = self
                    .class_dict
                    .nearest_common_ancestor(&lvar_info.ty, &expr.ty)
                {
                    // Upgrade lvar type (eg. from `None` to `Maybe<Int>`)
                    lvar_info.ty = t.clone();
                    if let Some(cidx) = opt_cidx {
                        self.ctx_stack
                            .lambda_ctx_mut()
                            .unwrap()
                            .update_capture_ty(cidx, t);
                    }
                } else {
                    return Err(type_checking::invalid_reassign_error(
                        &lvar_info.ty,
                        &expr.ty,
                        name,
                    ));
                }
            }
            Ok(lvar_info.assign_expr(expr))
        } else {
            Err(error::assign_to_undeclared_lvar(name, locs))
        }
    }

    /// Instance variable declaration
    fn convert_ivar_decl(
        &mut self,
        name: &str,
        opt_typ: &Option<UnresolvedTypeName>,
        rhs: &AstExpression,
        readonly: &bool,
        locs: &LocationSpan,
    ) -> Result<HirExpression> {
        if !self.ctx_stack.in_initializer() {
            return Err(error::ivar_decl_outside_initializer(name, locs));
        }
        let expr = self.convert_expr(rhs)?;
        let ivar_ty = if let Some(typ) = opt_typ {
            // Has type annotation (`var @a: Maybe<Int> = None`)
            let ty = self.resolve_var_type_annotation(typ)?;
            if !self
                .class_dict
                .conforms(&expr.ty, &self.ctx_stack.apply_when(&ty))
            {
                return Err(error::type_error(&format!(
                    "instance variable `{}' is declared as {:?} but tried to assign a {:?}",
                    name, ty, expr.ty
                )));
            }
            ty
        } else {
            expr.ty.clone()
        };
        let idx = self.declare_ivar(name, &ivar_ty, *readonly)?;
        crate::type_system::variance::check_ivar(
            &self.class_dict,
            &self.ctx_stack.current_class_typarams(),
            &ivar_ty,
            *readonly,
            locs,
        )?;
        let receiver = self.convert_self_expr(locs);
        Ok(Hir::ivar_assign(
            name,
            idx,
            expr,
            !*readonly,
            receiver,
            locs.clone(),
        ))
    }

    /// Instance variable reassignment (`@a = ...`)
    fn convert_ivar_assign(
        &mut self,
        name: &str,
        rhs: &AstExpression,
        locs: &LocationSpan,
    ) -> Result<HirExpression> {
        let expr = self.convert_expr(rhs)?;
        let base_ty = self.ctx_stack.self_ty().erasure_ty();

        let ivar = self
            .class_dict
            .find_ivar(&base_ty.fullname.to_class_fullname(), name)
            .cloned();
        if let Some(ivar) = ivar {
            if ivar.readonly {
                return Err(error::program_error(&format!(
                    "instance variable `{}' is readonly",
                    name
                )));
            }
            if !self
                .class_dict
                .conforms(&expr.ty, &self.ctx_stack.apply_when(&ivar.ty))
            {
                return Err(error::type_error(&format!(
                    "instance variable `{}' has type {:?} but tried to assign a {:?}",
                    name, ivar.ty, expr.ty
                )));
            }
            // Obtain `self` via `convert_self_expr` so that inside a lambda it
            // resolves to the captured self (arg 0 is `$fn`, not `self`).
            let receiver = self.convert_self_expr(locs);
            Ok(Hir::ivar_assign(
                name,
                ivar.idx,
                expr,
                false,
                receiver,
                locs.clone(),
            ))
        } else {
            Err(error::assign_to_undeclared_ivar(name, locs))
        }
    }

    /// Resolve the type annotation of `var`/`let` (`var a: T = ...`)
    fn resolve_var_type_annotation(&self, typ: &UnresolvedTypeName) -> Result<TermTy> {
        let namespace = self.ctx_stack.const_scopes().next().unwrap();
        let ty = self.class_dict.resolve_typename(
            &namespace,
            &self.ctx_stack.current_class_typarams(),
            &self.ctx_stack.current_method_typarams(),
            typ,
        )?;
        crate::type_system::bounds::check_annotation(&self.class_dict, &ty, &typ.locs)?;
        Ok(ty)
    }

    /// Declare a new ivar
    fn declare_ivar(&mut self, name: &str, ty: &TermTy, readonly: bool) -> Result<usize> {
        let self_ty = &self.ctx_stack.self_ty();
        let method_ctx = self.ctx_stack.method_ctx_mut().unwrap();
        if let Some(super_ivar) = method_ctx.super_ivars.get(name) {
            if super_ivar.ty != *ty {
                return Err(error::type_error(&format!(
                    "type of {} of {:?} is {:?} but it is defined as {:?} in the superclass",
                    &name, &self_ty, ty, super_ivar.ty
                )));
            }
            if super_ivar.readonly != readonly {
                return Err(error::type_error(&format!(
                    "mutability of {} of {:?} differs from the inherited one",
                    &name, &self_ty
                )));
            }
            // This is not a declaration (assigning to an ivar defined in superclass)
            Ok(super_ivar.idx)
        } else {
            // TODO: check duplicates
            let idx = method_ctx.super_ivars.len() + method_ctx.iivars.len();
            method_ctx.iivars.insert(
                name.to_string(),
                SkIVar {
                    idx,
                    name: name.to_string(),
                    ty: ty.clone(),
                    readonly,
                },
            );
            Ok(idx)
        }
    }

    /// Constant assignment (only occurs in the toplevel)
    fn convert_const_assign(
        &mut self,
        names: &[String],
        rhs: &AstExpression,
        locs: &LocationSpan,
    ) -> Result<HirExpression> {
        // TODO: forbid `A::B = 1`
        let fullname = toplevel_const(&names.join("::"));
        let hir_expr = self.convert_expr(rhs)?;
        self.constants.insert(fullname.clone(), hir_expr.ty.clone());
        Ok(Hir::const_assign(fullname, hir_expr, locs.clone()))
    }

    pub(super) fn convert_lambda_expr(
        &mut self,
        params: &[shiika_ast::BlockParam],
        exprs: &[AstExpression],
        is_fn: &bool,
        locs: &LocationSpan,
    ) -> Result<HirExpression> {
        let namespace = self.ctx_stack.const_scopes().next().unwrap();
        let hir_params = params::convert_block_params(
            &self.class_dict,
            &namespace,
            params,
            &self.ctx_stack.current_class_typarams(),
            &self.ctx_stack.current_method_typarams(),
            Default::default(),
        )?;
        let hir_params = self.ctx_stack.apply_when_params(hir_params);

        // Convert lambda body
        self.ctx_stack
            .push(HirMakerContext::lambda(*is_fn, hir_params.clone()));
        let hir_exprs = self.convert_exprs(exprs)?;
        let mut lambda_ctx = self.ctx_stack.pop_lambda_ctx();

        // The fn's return type is the common type of the body's tail and every
        // `break x` value. Casting the body to it keeps the erased lambda ABI
        // consistent, so the caller unboxes the result at the right type. A
        // diverging body (`Never`, e.g. it ends in `break`) is left as-is: it
        // transfers control and produces no value to cast.
        let ret_ty = self.merge_fn_ret_ty(&hir_exprs.ty, &lambda_ctx.break_tys)?;
        let hir_exprs = if hir_exprs.ty.is_never_type() || hir_exprs.ty.equals_to(&ret_ty) {
            hir_exprs
        } else {
            Hir::bit_cast(ret_ty.clone(), hir_exprs)
        };

        let captures = self._resolve_lambda_captures(lambda_ctx.captures);
        let fn_ty = block::lambda_ty(&hir_params, &ret_ty);
        let tyarg_class_exprs = self.tyarg_class_objects(&fn_ty, locs);
        Ok(Hir::lambda_expr(
            fn_ty,
            self.create_lambda_name(),
            hir_params,
            hir_exprs,
            captures,
            extract_lvars(&mut lambda_ctx.lvars),
            lambda_ctx.has_break,
            ret_ty,
            tyarg_class_exprs,
            locs.clone(),
        ))
    }

    /// Compute a `fn`'s return type as the common type of the body's tail
    /// value (`body_ty`) and every `break x` value (`break_tys`). `Never`
    /// operands (a diverging tail or `break`) are skipped. Returns an error if
    /// two of them have no common type (which would make the erased return
    /// value be reinterpreted at the wrong type by the caller).
    fn merge_fn_ret_ty(
        &self,
        body_ty: &TermTy,
        break_tys: &[(TermTy, LocationSpan)],
    ) -> Result<TermTy> {
        let mut acc = body_ty.clone();
        for (break_ty, break_locs) in break_tys {
            if acc.is_never_type() {
                acc = break_ty.clone();
            } else if break_ty.is_never_type() {
                // keep acc
            } else if let Some(t) = self.class_dict.nearest_common_ancestor(&acc, break_ty) {
                acc = t;
            } else {
                let main_msg = format!(
                    "`break' value type {} does not match the fn's return type {}",
                    break_ty, acc
                );
                let sub_msg = format!("this `break' returns {}", break_ty);
                let report = skc_error::build_report(main_msg, break_locs, |r, locs_span| {
                    r.with_label(skc_error::Label::new(locs_span).with_message(sub_msg))
                });
                return Err(error::type_error(report));
            }
        }
        Ok(acc)
    }

    /// Returns a newly created name for a lambda
    pub fn create_lambda_name(&mut self) -> String {
        self.lambda_ct += 1;
        let lambda_id = self.lambda_ct;
        format!(
            "lambda_{}_in_{}",
            lambda_id,
            self.ctx_stack.describe_current_place()
        )
    }

    /// Resolve LambdaCapture into HirExpression
    /// Also handles forwarding captured variables among nested lambdas
    fn _resolve_lambda_captures(
        &mut self,
        lambda_captures: Vec<LambdaCapture>,
    ) -> Vec<HirLambdaCapture> {
        let mut ret = vec![];
        for cap in lambda_captures {
            let captured_here = if let HirMakerContext::Lambda(_) = self.ctx_stack.top() {
                cap.is_lambda_scope && cap.ctx_idx == self.ctx_stack.len() - 1
            } else {
                !cap.is_lambda_scope
            };
            if captured_here {
                // The variable is in this scope
                let detail = match cap.detail {
                    LambdaCaptureDetail::CapLVar { name }
                    | LambdaCaptureDetail::CapOmittableArg { name } => {
                        HirLambdaCaptureDetail::CaptureLVar { name }
                    }
                    LambdaCaptureDetail::CapFnArg { idx } => {
                        HirLambdaCaptureDetail::CaptureArg { idx }
                    }
                    LambdaCaptureDetail::CapMethodTyArg { idx, n_params } => {
                        HirLambdaCaptureDetail::CaptureMethodTyArg { idx, n_params }
                    }
                    LambdaCaptureDetail::CapSelf => HirLambdaCaptureDetail::CaptureSelf,
                };
                ret.push(HirLambdaCapture {
                    ty: cap.ty,
                    upcast_needed: cap.upcast_needed,
                    readonly: cap.readonly,
                    detail,
                });
            } else {
                // The variable is in outer scope
                let ty = cap.ty.clone();
                let upcast_needed = cap.upcast_needed;
                let readonly = cap.readonly;
                let cidx = self
                    .ctx_stack
                    .lambda_ctx_mut()
                    .expect("[BUG] no lambda_ctx found")
                    .push_lambda_capture(cap);
                ret.push(HirLambdaCapture {
                    ty,
                    upcast_needed,
                    readonly,
                    detail: HirLambdaCaptureDetail::CaptureFwd { cidx },
                });
            }
        }
        ret
    }

    /// Generate local variable reference or method call with implicit receiver(self)
    fn convert_bare_name(&mut self, name: &str, locs: &LocationSpan) -> Result<HirExpression> {
        // Found a local variable
        if let (Some(lvar_info), _) = self._find_var(name, locs.clone(), false)? {
            return Ok(lvar_info.ref_expr());
        }

        method_call::convert_method_call(
            self,
            &None,
            &method_firstname(name),
            &Default::default(),
            Default::default(),
            locs,
        )
    }

    /// Return the variable of the given name, if any
    fn _lookup_var(&mut self, name: &str, locs: LocationSpan) -> Result<Option<LVarInfo>> {
        let (lvar, _) = self._find_var(name, locs, false)?;
        Ok(lvar)
    }

    /// Find the variable of the given name.
    /// If it is a free variable, lambda_ctx.captures will be modified
    fn _find_var(
        &mut self,
        name: &str,
        locs: LocationSpan,
        updating: bool,
    ) -> Result<(Option<LVarInfo>, Option<usize>)> {
        if self.ctx_stack.lambda_ctx().is_some() {
            let (mut found, opt_cap) = self.__find_var(true, name, locs, updating)?;
            let opt_cidx = if let Some(cap) = opt_cap {
                let lambda_ctx = self.ctx_stack.lambda_ctx_mut().unwrap();
                if let Some(existing) = lambda_ctx.check_already_captured(&cap) {
                    if let Some(x) = found.as_mut() {
                        x.set_cidx(existing)
                    }
                    Some(existing)
                } else {
                    let cidx = lambda_ctx.push_lambda_capture(cap);
                    if let Some(x) = found.as_mut() {
                        x.set_cidx(cidx)
                    }
                    Some(cidx)
                }
            } else {
                None
            };
            Ok((found, opt_cidx))
        } else {
            let (found, _) = self.__find_var(false, name, locs, updating)?;
            Ok((found, None))
        }
    }

    fn __find_var(
        &mut self,
        in_lambda: bool,
        name: &str,
        locs: LocationSpan,
        updating: bool,
    ) -> Result<(Option<LVarInfo>, Option<LambdaCapture>)> {
        let mut lambda_seen = false;
        let mut result = (None, None);
        let mut captured = None;
        for scope in self.ctx_stack.lvar_scopes() {
            let is_lambda_capture = in_lambda && lambda_seen;
            if let Some(lvar) = scope.lvars.get(name) {
                if updating && lvar.readonly {
                    return Err(error::program_error(&format!(
                        "cannot reassign to `{}' (Hint: declare it with `var')",
                        name
                    )));
                }
                if is_lambda_capture {
                    captured = Some((scope.ctx_idx, name));
                    let cap = LambdaCapture {
                        ctx_idx: scope.ctx_idx,
                        is_lambda_scope: scope.is_lambda_scope,
                        ty: lvar.ty.clone(),
                        upcast_needed: false,
                        readonly: lvar.readonly,
                        detail: LambdaCaptureDetail::CapLVar {
                            name: name.to_string(),
                        },
                    };
                    let lvar_info = LVarInfo {
                        ty: lvar.ty.clone(),
                        annotated: lvar.annotated,
                        detail: LVarDetail::OuterScope_ {
                            readonly: lvar.readonly,
                        },
                        locs,
                    };
                    result = (Some(lvar_info), Some(cap));
                    break;
                } else {
                    let lvar_info = LVarInfo {
                        ty: lvar.ty.clone(),
                        annotated: lvar.annotated,
                        detail: LVarDetail::CurrentScope {
                            name: name.to_string(),
                        },
                        locs,
                    };
                    return Ok((Some(lvar_info), None));
                }
            }
            if let Some((idx, param)) = find_param(scope.params, name) {
                if updating {
                    return Err(error::program_error(&format!(
                        "you cannot reassign to argument `{}'",
                        name
                    )));
                }
                if is_lambda_capture {
                    let detail = if param.has_default {
                        LambdaCaptureDetail::CapOmittableArg {
                            name: param.name.clone(),
                        }
                    } else {
                        LambdaCaptureDetail::CapFnArg { idx }
                    };
                    let cap = LambdaCapture {
                        ctx_idx: scope.ctx_idx,
                        is_lambda_scope: scope.is_lambda_scope,
                        ty: param.ty.clone(),
                        upcast_needed: false,
                        readonly: true,
                        detail,
                    };
                    let lvar_info = LVarInfo {
                        ty: param.ty.clone(),
                        annotated: true,
                        detail: LVarDetail::OuterScope_ { readonly: true },
                        locs,
                    };
                    return Ok((Some(lvar_info), Some(cap)));
                } else {
                    let detail = if param.has_default {
                        LVarDetail::OmittableArgument {
                            name: param.name.clone(),
                        }
                    } else {
                        LVarDetail::Argument {
                            idx,
                            is_lambda: scope.is_lambda_scope,
                        }
                    };
                    let lvar_info = LVarInfo {
                        ty: param.ty.clone(),
                        annotated: true,
                        detail,
                        locs,
                    };
                    return Ok((Some(lvar_info), None));
                }
            }
            if scope.is_lambda_scope {
                lambda_seen = true;
            }
        }
        if let Some((ctx_idx, name)) = captured {
            // Set `captured` to `true` so that this lvar is allocated on heap, not stack.
            // (PERF: technically, it can be on the stack if the lambda does not live
            // after returning the method.)
            let ctx = self.ctx_stack.get_mut(ctx_idx);
            ctx.set_lvar_captured(name, true);
            Ok(result)
        } else {
            Ok((None, None))
        }
    }

    fn convert_ivar_ref(&mut self, name: &str, locs: &LocationSpan) -> Result<HirExpression> {
        let base_ty = self.ctx_stack.self_ty().erasure_ty();
        let found = self
            .class_dict
            .find_ivar(&base_ty.fullname.to_class_fullname(), name)
            .or_else(|| {
                self.ctx_stack
                    .method_ctx()
                    .as_ref()
                    .unwrap()
                    .iivars
                    .get(name)
            })
            .cloned();
        match found {
            Some(ivar) => {
                // `@ivar` reads from `self`; obtain it via `convert_self_expr`
                // so that inside a lambda it resolves to the captured self
                // (the lambda's arg 0 is `$fn`, not `self`).
                let receiver = self.convert_self_expr(locs);
                Ok(Hir::ivar_ref(
                    self.ctx_stack.apply_when(&ivar.ty),
                    name.to_string(),
                    ivar.idx,
                    receiver,
                    locs.clone(),
                ))
            }
            None => {
                let main_msg = format!("ivar `{}' was not found in {}", name, base_ty);
                let report = skc_error::build_report(main_msg, locs, |r, locs_span| {
                    r.with_label(skc_error::Label::new(locs_span))
                });
                Err(error::program_error(report))
            }
        }
    }

    /// Resolve a capitalized identifier, which is either a constant name or
    /// a type parameter reference
    pub fn convert_capitalized_name(
        &mut self,
        name: &UnresolvedConstName,
        locs: &LocationSpan,
    ) -> Result<HirExpression> {
        // Check if it is a typaram ref
        if name.0.len() == 1 {
            let s = name.0.first().unwrap();
            if let Some(typaram_ref) = self.ctx_stack.lookup_typaram(s) {
                return Ok(self.tvar_ref(typaram_ref, locs));
            }
        }

        for namespace in self.ctx_stack.const_scopes() {
            let resolved = resolved_const_name(namespace, name.0.to_vec());
            let full = resolved.to_const_fullname();
            if let Some(ty) = self._lookup_const(&full) {
                return Ok(Hir::const_ref(ty, full, locs.clone()));
            }
        }
        let main_msg = format!("constant `{}' was not found", name.0.join("::"));
        let report = skc_error::build_report(main_msg, locs, |r, locs_span| {
            r.with_label(skc_error::Label::new(locs_span))
        });
        Err(error::program_error(report))
    }

    /// Returns the type of `self`. In an instance method of a module, it is
    /// `Self` of the module.
    fn self_expr_ty(&self) -> TermTy {
        let self_ty = self.ctx_stack.self_ty();
        if self_ty.is_typaram_ref() || self_ty.is_metaclass() {
            return self_ty;
        }
        let fullname = self_ty.erasure().to_type_fullname();
        match self.class_dict.find_type(&fullname) {
            Some(sk_type) if sk_type.is_module() => self.ctx_stack.apply_when(
                &ClassDict::module_self_ty(&fullname, &sk_type.base().typarams),
            ),
            _ => self_ty,
        }
    }

    /// Get the value of a class-wise or method-wise type argument.
    /// `typaram_ref` may or may not be `as_class`.
    pub fn tvar_ref(&mut self, typaram_ref: TyParamRef, locs: &LocationSpan) -> HirExpression {
        let typaram_ref = if typaram_ref.as_class {
            typaram_ref.as_type()
        } else {
            typaram_ref
        };
        // The value of `T` is the class object (eg. `Meta:Int` for `T := Int`)
        let cls_ty = typaram_ref.as_class().into_term_ty();
        match typaram_ref.kind {
            TyParamKind::SelfType => {
                // `lookup_typaram` never returns `Self`
                panic!("[BUG] tvar_ref for `Self' is not supported")
            }
            TyParamKind::Class => {
                if let Some(expr) = self.module_tvar_ref(&typaram_ref, &cls_ty, locs) {
                    return expr;
                }
                let self_expr = if self.ctx_stack.lambda_ctx().is_some() {
                    // Inside a lambda, `self` must be captured
                    self.convert_self_expr(locs)
                } else {
                    let base_ty = self.ctx_stack.self_ty().erasure_ty();
                    Hir::self_expression(base_ty, locs.clone())
                };
                Hir::class_tvar_ref(cls_ty, typaram_ref, self_expr, locs.clone())
            }
            TyParamKind::Method => {
                let (method_ctx, method_ctx_idx, opt_lambda_ctx) =
                    self.ctx_stack.method_and_lambda_ctx();
                let n_params = method_ctx.signature.params.len();
                if let Some(lambda_ctx) = opt_lambda_ctx {
                    // We're in a lambda so the tyarg should be captured in it
                    let cap = LambdaCapture {
                        ctx_idx: method_ctx_idx,
                        is_lambda_scope: false,
                        ty: typaram_ref.upper_bound.to_term_ty().meta_ty(),
                        upcast_needed: false,
                        readonly: true,
                        detail: LambdaCaptureDetail::CapMethodTyArg {
                            idx: typaram_ref.idx,
                            n_params,
                        },
                    };
                    let cidx = if let Some(existing) = lambda_ctx.check_already_captured(&cap) {
                        existing
                    } else {
                        lambda_ctx.push_lambda_capture(cap)
                    };
                    Hir::lambda_capture_ref(cls_ty, cidx, true, locs.clone())
                } else {
                    // Not in a lambda so we can just get the tyarg
                    Hir::method_tvar_ref(cls_ty, typaram_ref, n_params, locs.clone())
                }
            }
        }
    }

    /// Get the value of a type parameter of the module in a module method.
    /// It cannot be taken from `self.class` (see `SkModule::tyarg_method_name`)
    /// so call the method which returns it via the wtable.
    /// Returns `None` if not in a module.
    fn module_tvar_ref(
        &mut self,
        typaram_ref: &TyParamRef,
        cls_ty: &TermTy,
        locs: &LocationSpan,
    ) -> Option<HirExpression> {
        let self_ty = self.ctx_stack.self_ty();
        if self_ty.is_typaram_ref() || self_ty.is_metaclass() {
            return None;
        }
        let Some(SkType::Module(sk_module)) = self
            .class_dict
            .find_type(&self_ty.erasure().to_type_fullname())
        else {
            return None;
        };
        let module = sk_module.fullname();
        let name = SkModule::tyarg_method_name(&module, typaram_ref.idx);
        let (_, method_idx) = sk_module
            .base
            .method_sigs
            .get(&name)
            .unwrap_or_else(|| panic!("[BUG] {}#{} not indexed", module, name));
        let method_idx = *method_idx;
        let self_expr = self.convert_self_expr(locs);
        let call = Hir::module_method_call(
            ty::raw("Class"),
            self_expr,
            module,
            name,
            method_idx,
            vec![],
            vec![],
        );
        Some(Hir::bit_cast(cls_ty.clone(), call))
    }

    /// Check if a constant is registered
    fn _lookup_const(&self, full: &ConstFullname) -> Option<TermTy> {
        self.constants
            .get(full)
            .or_else(|| self.imported_constants.get(full))
            .cloned()
    }

    /// Expr of the form `A<B>`. `A` is limited to a capitalized identifier
    /// or a sequence of them (eg. `X::Y::Z`.)
    fn convert_specialize_expr(
        &mut self,
        base_name: &UnresolvedConstName,
        args: &[AstExpression],
        locs: &LocationSpan,
    ) -> Result<HirExpression> {
        debug_assert!(!args.is_empty());
        let base_expr = self.resolve_class_expr(base_name, locs)?;
        let mut arg_exprs = vec![];
        let mut type_args = vec![];
        for arg in args {
            let cls_expr = match &arg.body {
                AstExpressionBody::CapitalizedName(n) => self.resolve_class_expr(n, &arg.locs)?,
                AstExpressionBody::SpecializeExpression {
                    base_name: n,
                    args: a,
                } => self.convert_specialize_expr(n, a, locs)?,
                _ => panic!("[BUG] unexpected arg in SpecializeExpression"),
            };
            type_args.push(cls_expr.ty.as_type_argument());
            arg_exprs.push(cls_expr);
        }

        let sk_type = self
            .class_dict
            .get_type(&base_expr.ty.instance_ty().base_type_name());
        type_checking::check_class_specialization(sk_type, &arg_exprs, locs)?;
        crate::type_system::bounds::check_specialization_tyargs(
            &self.class_dict,
            sk_type,
            &type_args,
            locs,
        )?;

        let meta_spe_ty = base_expr.ty.specialized_ty(type_args);
        Ok(Hir::method_call(
            meta_spe_ty,
            base_expr,
            method_fullname_raw("Class", "<>"),
            vec![self.create_array_instance_(arg_exprs, ty::raw("Class"), LocationSpan::todo())],
            Default::default(),
            true,
        ))
    }

    pub fn resolve_class_expr(
        &mut self,
        name: &UnresolvedConstName,
        locs: &LocationSpan,
    ) -> Result<HirExpression> {
        let e = self.convert_capitalized_name(name, locs)?;
        self.assert_class_expr(&e, locs)?;
        Ok(e)
    }

    /// Check if `e` evaluates to a class object.
    fn assert_class_expr(&self, e: &HirExpression, locs: &LocationSpan) -> Result<()> {
        if e.ty.is_metaclass() || e.ty.is_typaram_ref() {
            Ok(())
        } else {
            Err(error::not_a_class_expression(&e.ty, locs))
        }
    }

    fn convert_pseudo_variable(
        &mut self,
        token: &Token,
        locs: &LocationSpan,
    ) -> Result<HirExpression> {
        match token {
            Token::KwSelf => Ok(self.convert_self_expr(locs)),
            Token::KwTrue => Ok(Hir::boolean_literal(true, locs.clone())),
            Token::KwFalse => Ok(Hir::boolean_literal(false, locs.clone())),
            _ => panic!("[BUG] not a pseudo variable token: {:?}", token),
        }
    }

    /// Generate HIR for an array literal
    fn convert_array_literal(
        &mut self,
        item_exprs: &[AstExpression],
        locs: &LocationSpan,
    ) -> Result<HirExpression> {
        let item_exprs = item_exprs
            .iter()
            .map(|expr| self.convert_expr(expr))
            .collect::<Result<Vec<_>, _>>()?;

        let item_ty = self.array_item_ty(&item_exprs);
        let ary_ty = ty::spe("Array", vec![item_ty]);
        let class_expr = self.get_class_object(&ary_ty.meta_ty(), locs);
        Ok(Hir::array_literal(
            ary_ty,
            item_exprs,
            class_expr,
            locs.clone(),
        ))
    }

    pub fn create_array_instance(
        &mut self,
        item_exprs: Vec<HirExpression>,
        locs: LocationSpan,
    ) -> HirExpression {
        let item_ty = self.array_item_ty(&item_exprs);
        self.create_array_instance_(item_exprs, item_ty, locs)
    }

    fn array_item_ty(&self, item_exprs: &[HirExpression]) -> TermTy {
        if item_exprs.is_empty() {
            return ty::raw("Object");
        }
        let mut item_ty = item_exprs[0].ty.clone();
        if item_exprs.len() == 1 {
            return item_ty;
        }
        for expr in item_exprs {
            item_ty = self
                .class_dict
                .nearest_common_ancestor(&item_ty, &expr.ty)
                .expect("array literal elements type mismatch");
        }
        item_ty
    }

    /// Expand `[123]` into `tmp=Array<X>.new; tmp.push(123)`
    pub fn create_array_instance_(
        &mut self,
        item_exprs: Vec<HirExpression>,
        item_ty: TermTy,
        locs: LocationSpan,
    ) -> HirExpression {
        let ary_ty = ty::spe("Array", vec![item_ty]);
        let mut exprs = vec![];

        let tmp_name = self.generate_lvar_name("ary");
        let readonly = true;
        self.ctx_stack
            .declare_lvar(&tmp_name, ary_ty.clone(), readonly);

        // `Array<X>.new`
        let call_new = Hir::method_call(
            ary_ty.clone(),
            self.get_class_object(&ary_ty.meta_ty(), &locs),
            method_fullname_raw("Meta:Array", "new"),
            vec![],
            Default::default(),
            false,
        );
        exprs.push(Hir::lvar_decl(
            tmp_name.clone(),
            call_new,
            readonly,
            locs.clone(),
        ));

        // `tmp.push(item)`
        for item_expr in item_exprs {
            exprs.push(Hir::method_call(
                ty::raw("Void"),
                Hir::lvar_ref(ary_ty.clone(), tmp_name.clone(), locs.clone()),
                method_fullname_raw("Array", "push"),
                vec![Hir::bit_cast(ty::raw("Object"), item_expr)],
                Default::default(),
                false,
            ));
        }

        exprs.push(Hir::lvar_ref(ary_ty.clone(), tmp_name, locs.clone()));
        Hir::parenthesized_expression(ary_ty, exprs, locs)
    }

    pub(crate) fn convert_self_expr(&mut self, locs: &LocationSpan) -> HirExpression {
        let self_ty = self.self_expr_ty();
        if self.ctx_stack.lambda_ctx().is_none() {
            return Hir::self_expression(self_ty, locs.clone());
        }
        // Inside a lambda: capture `self` from the enclosing method/toplevel
        // (because the lambda's arg 0 is `$fn`, not `self`).
        let cap = LambdaCapture {
            ctx_idx: 0,
            is_lambda_scope: false,
            ty: self_ty.clone(),
            upcast_needed: false,
            readonly: true,
            detail: LambdaCaptureDetail::CapSelf,
        };
        let lambda_ctx = self.ctx_stack.lambda_ctx_mut().unwrap();
        let cidx = if let Some(existing) = lambda_ctx.check_already_captured(&cap) {
            existing
        } else {
            lambda_ctx.push_lambda_capture(cap)
        };
        Hir::lambda_capture_ref(self_ty, cidx, true, locs.clone())
    }

    pub(super) fn convert_string_literal(
        &mut self,
        content: &str,
        locs: &LocationSpan,
    ) -> HirExpression {
        let idx = self.register_string_literal(content);
        Hir::string_literal(idx, locs.clone())
    }

    pub(super) fn register_string_literal(&mut self, content: &str) -> usize {
        let idx = self.str_literals.len();
        self.str_literals.push(content.to_string());
        idx
    }
}
