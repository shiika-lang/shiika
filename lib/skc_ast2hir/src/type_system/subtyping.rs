use crate::class_dict::ClassDict;
use shiika_core::{ty, ty::*};

/// Return true if `ty1` conforms to `ty2` i.e.
/// an object of the type `ty1` is included in the set of objects represented by the type `ty2`
#[allow(clippy::if_same_then_else)]
pub fn conforms(c: &ClassDict, ty1: &TermTy, ty2: &TermTy) -> bool {
    // `Never` is bottom type (i.e. subclass of any class)
    if ty1.is_never_type() {
        true
    } else if ty1.equals_to(ty2) {
        true
    } else {
        match (&ty1.body, &ty2.body) {
            (TyBody::TyPara(ref1), TyBody::TyPara(ref2)) => {
                if ref1 == ref2 {
                    // Same typaram (bounds may differ in how they are written)
                    true
                } else {
                    // A value of `ref1` conforms to `ref2` only if it is
                    // known to be a subtype of the lower bound of `ref2`
                    conforms(
                        c,
                        &ty1.upper_bound().into_term_ty(),
                        &ref2.lower_bound.to_term_ty(),
                    )
                }
            }
            (TyBody::TyPara(_), _) => {
                // Note: when `ty1` is `as_class`, this is a metaclass (eg. `Meta:Int`)
                let u1 = ty1.upper_bound().into_term_ty();
                conforms(c, &u1, ty2)
            }
            (_, TyBody::TyPara(ref2)) => {
                // The actual type of `ref2` may be any type between its
                // bounds, so `ty1` must conform to the lower bound
                let l2 = ref2.lower_bound.to_term_ty();
                conforms(c, ty1, &l2)
            }
            (TyBody::TyRaw(raw1), TyBody::TyRaw(raw2)) => {
                let mod1 = c.get_type(&raw1.erasure().to_type_fullname()).is_module();
                let mod2 = c.get_type(&raw2.erasure().to_type_fullname()).is_module();
                match (mod1, mod2) {
                    (true, true) => module_conforms_to_module(c, raw1, raw2),
                    (true, false) => module_conforms_to_class(c, ty1, ty2),
                    (false, true) => class_conforms_to_module(c, ty1, raw2),
                    (false, false) => class_conforms_to_class(c, ty1, ty2),
                }
            }
        }
    }
}

// Return true only if `ty2` is the top type
fn module_conforms_to_class(_c: &ClassDict, _ty1: &TermTy, ty2: &TermTy) -> bool {
    ty2.fullname.0 == "Object"
}

// Return true if `ty1` (or one of its ancestor) includes the module
fn class_conforms_to_module(c: &ClassDict, ty1: &TermTy, m: &LitTy) -> bool {
    ancestor_types(c, ty1).iter().any(|t| includes(c, t, m))
}

// Return true if `class` (eg. `Array<Int>`) includes `module` (eg. `Enumerable<Int>`)
fn includes(c: &ClassDict, class: &TermTy, module: &LitTy) -> bool {
    let sk_class = c.get_class(&class.erasure().to_class_fullname());
    sk_class.includes.iter().any(|m| {
        // Conditional conformance (`implement` in `when`)
        let conds_hold = sk_class.include_conds_of(m).iter().all(|cond| {
            let cond = cond.substitute(class.tyargs(), Default::default());
            crate::type_system::bounds::when_cond_holds(c, &cond)
        });
        if !conds_hold {
            return false;
        }
        // eg. Make `Enumerable<Int>` from `Enumerable<T>` and `Array<Int>`
        let ms = m.ty().substitute(class.tyargs(), Default::default());
        if ms == *module {
            true
        } else if ms.base_name == module.base_name && ms.is_meta == module.is_meta {
            // Compare type arguments according to the variance of the module's typarams
            tyargs_conform(c, &ms.to_term_ty(), &module.to_term_ty())
        } else {
            false
        }
    })
}

#[allow(clippy::if_same_then_else)]
fn class_conforms_to_class(c: &ClassDict, ty1: &TermTy, ty2: &TermTy) -> bool {
    let ancestors = ancestor_types(c, ty1);
    if ty1.erasure() == ty2.erasure() && !ty2.has_type_args() {
        // eg. `Array<Int>` conforms to `Array`
        true
    } else if let Some(t1) = ancestors.iter().find(|t| t.same_base(ty2)) {
        if t1.equals_to(ty2) {
            true
        } else if t1.tyargs().iter().all(|t| t.is_never_type()) {
            true
        } else if tyargs_conform(c, t1, ty2) {
            true
        } else {
            // Special care for void funcs
            is_void_fn(ty2)
        }
    } else {
        false
    }
}

/// Compare the type arguments of `t1` and `t2` (which have the same base type)
/// according to the variance of each type parameter.
fn tyargs_conform(c: &ClassDict, t1: &TermTy, t2: &TermTy) -> bool {
    let typarams = &c.get_type(&t1.erasure().to_type_fullname()).base().typarams;
    debug_assert_eq!(typarams.len(), t1.tyargs().len());
    typarams
        .iter()
        .zip(t1.tyargs().iter().zip(t2.tyargs().iter()))
        .all(|(tp, (a1, a2))| match tp.variance {
            Variance::Invariant => a1.equals_to(a2),
            Variance::Covariant => conforms(c, a1, a2),
            Variance::Contravariant => conforms(c, a2, a1),
        })
}

/// Returns if `ty` is a void-returning function (eg. `Fn1<Int, Void>`)
fn is_void_fn(ty: &TermTy) -> bool {
    if let Some(tys) = ty.fn_x_info() {
        tys.last().unwrap().is_void_type()
    } else {
        false
    }
}

/// Returns the nearest common ancestor of the classes
/// Returns `None` if there is no common ancestor except `Object`, the
/// top type. However, returns `Some(Object)` when either of the arguments
/// is `Object`.
pub fn nearest_common_ancestor(c: &ClassDict, ty1: &TermTy, ty2: &TermTy) -> Option<TermTy> {
    if ty1 == ty2 {
        return Some(ty1.clone());
    }
    let t = _nearest_common_ancestor(c, ty1, ty2);
    let obj = ty::raw("Object");
    if t == obj {
        if *ty1 == obj || *ty2 == obj {
            Some(obj)
        } else {
            // No common ancestor found (except `Object`)
            None
        }
    } else {
        Some(t)
    }
}

/// Find common ancestor of two types
fn _nearest_common_ancestor(c: &ClassDict, ty1_: &TermTy, ty2_: &TermTy) -> TermTy {
    let ty1 = ty1_.upper_bound().into_term_ty();
    let ty2 = ty2_.upper_bound().into_term_ty();
    let ancestors1 = ancestor_types(c, &ty1);
    let ancestors2 = ancestor_types(c, &ty2);
    for t2 in &ancestors2 {
        let mut t = None;
        for t1 in &ancestors1 {
            if t1.equals_to(t2) {
                t = Some(t1);
                break;
            } else if t1.same_base(t2) {
                if conforms(c, t1, t2) {
                    t = Some(t2);
                    break;
                } else if conforms(c, t2, t1) {
                    t = Some(t1);
                    break;
                }
            }
        }
        if let Some(t3) = t {
            return t3.clone();
        }
    }
    panic!("[BUG] _nearest_common_ancestor not found");
}

/// Return ancestor types of `ty`, including itself.
fn ancestor_types(class_dict: &ClassDict, ty: &TermTy) -> Vec<TermTy> {
    let mut v = vec![];
    let mut t = Some(ty.clone());
    while let Some(tt) = t {
        t = class_dict.supertype(&tt).map(|lit_ty| lit_ty.to_term_ty());
        v.push(tt);
    }
    v
}

/// Return true if the module `m1` (eg. `Comparable<Int>`) is `m2` (modulo
/// variance) or requires `m2` (eg. `Equatable<Int>`) directly or indirectly.
fn module_conforms_to_module(c: &ClassDict, m1: &LitTy, m2: &LitTy) -> bool {
    if m1.base_name == m2.base_name && m1.is_meta == m2.is_meta {
        return m1 == m2 || tyargs_conform(c, &m1.to_term_ty(), &m2.to_term_ty());
    }
    let sk_module = c.get_module(&m1.erasure().to_module_fullname());
    sk_module
        .specialized_supers(&m1.type_args)
        .iter()
        .any(|sup| module_conforms_to_module(c, sup.ty(), m2))
}
