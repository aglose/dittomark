//! detekt `MagicNumber` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/MagicNumber.kt

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "MagicNumber",
    origin: Origin::Detekt,
    set: "style",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &["**/test/**", "**/androidTest/**", "**/commonTest/**", "**/jvmTest/**", "**/androidUnitTest/**", "**/androidInstrumentedTest/**", "**/jsTest/**", "**/iosTest/**", "**/*.kts"],
    aliases: &[],
};

pub struct Rule {
    ignore_numbers: Vec<f64>,
    ignore_hash_code_function: bool,
    ignore_property_declaration: bool,
    ignore_local_variable_declaration: bool,
    ignore_constant_declaration: bool,
    ignore_companion_object_property_declaration: bool,
    ignore_annotation: bool,
    ignore_named_argument: bool,
    ignore_enums: bool,
    ignore_ranges: bool,
    ignore_extension_functions: bool,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule {
            ignore_numbers: Vec::new(),
            ignore_hash_code_function: true,
            ignore_property_declaration: true,
            ignore_local_variable_declaration: true,
            ignore_constant_declaration: true,
            ignore_companion_object_property_declaration: true,
            ignore_annotation: false,
            ignore_named_argument: true,
            ignore_enums: false,
            ignore_ranges: false,
            ignore_extension_functions: true,
        };
        r.configure(&RuleConfig::empty());
        r
    }
}

/// detekt's `parseAsDouble`, quirks included: it strips one each of the suffixes `ul`, `l`, `d`,
/// `f`, `u` in that order before looking for `0x`, so a hex literal loses a trailing `f` or `d`
/// digit (`0x1F` reads as 1, `0xF` does not parse at all and is never reported).
fn parse_as_double(raw: &str) -> Option<f64> {
    let mut t: String = raw.trim().to_ascii_lowercase().replace('_', "");
    for suffix in ["ul", "l", "d", "f", "u"] {
        if let Some(stripped) = t.strip_suffix(suffix) {
            t = stripped.to_string();
        }
    }
    if let Some(hex) = t.strip_prefix("0x") {
        return i64::from_str_radix(hex, 16).ok().filter(|_| !hex.starts_with(['+', '-'])).map(|v| v as f64);
    }
    if let Some(bin) = t.strip_prefix("0b") {
        return i64::from_str_radix(bin, 2).ok().filter(|_| !bin.starts_with(['+', '-'])).map(|v| v as f64);
    }
    // Java's Double.parseDouble: digits with an optional fraction and exponent, and an optional
    // sign. No hex, no inner whitespace.
    let b = t.as_bytes();
    if b.is_empty() || !b.iter().all(|c| c.is_ascii_digit() || matches!(c, b'.' | b'e' | b'+' | b'-')) {
        return None;
    }
    t.parse::<f64>().ok()
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        let mut numbers: Vec<f64> = cfg.list("ignoreNumbers", &["-1", "0", "1", "2"]).iter().filter_map(|n| parse_as_double(n)).collect();
        numbers.sort_by(|a, b| a.partial_cmp(b).unwrap());
        self.ignore_numbers = numbers;
        self.ignore_hash_code_function = cfg.bool("ignoreHashCodeFunction", true);
        self.ignore_property_declaration = cfg.bool("ignorePropertyDeclaration", true);
        self.ignore_local_variable_declaration = cfg.bool("ignoreLocalVariableDeclaration", true);
        self.ignore_constant_declaration = cfg.bool("ignoreConstantDeclaration", true);
        self.ignore_companion_object_property_declaration = cfg.bool("ignoreCompanionObjectPropertyDeclaration", true);
        self.ignore_annotation = cfg.bool("ignoreAnnotation", false);
        self.ignore_named_argument = cfg.bool("ignoreNamedArgument", true);
        self.ignore_enums = cfg.bool("ignoreEnums", false);
        self.ignore_ranges = cfg.bool("ignoreRanges", false);
        self.ignore_extension_functions = cfg.bool("ignoreExtensionFunctions", true);
    }

    fn kinds(&self) -> &'static [K] {
        &[K::IntConst, K::FloatConst]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let Some(parent) = tree.parent_of(n) else { return };
        let pk = tree.k(parent);

        // One walk up the ancestors answers every "is part of" question the options ask.
        let mut property = None; // nearest KtProperty
        let mut in_companion = None; // nearest KtObjectDeclaration is a companion
        let mut in_annotation = false;
        let mut in_enum_entry = false;
        let mut hash_code = None; // nearest KtNamedFunction is hashCode
        let mut value_argument = None; // nearest KtValueArgument (lambda arguments are ones too)
        let mut in_call = false;
        let mut cur = Some(parent);
        while let Some(a) = cur {
            match tree.k(a) {
                K::Property if property.is_none() => property = Some(a),
                K::ObjectDeclaration if in_companion.is_none() => in_companion = Some(is_companion(f, a)),
                K::AnnotationEntry => {
                    in_annotation = true;
                    in_call = true;
                }
                K::EnumEntry => {
                    in_enum_entry = true;
                    in_call = true;
                }
                K::Fun if hash_code.is_none() => {
                    hash_code = Some(
                        f.name(a) == Some(b"hashCode") && is_override(f, a) && value_params(f, a).next().is_none() && receiver_type(f, a).is_none(),
                    )
                }
                K::ValueArgument | K::LambdaArgument if value_argument.is_none() => value_argument = Some(a),
                K::Call | K::SuperTypeCallEntry | K::ConstructorDelegationCall => in_call = true,
                _ => {}
            }
            cur = tree.parent_of(a);
        }

        let is_property = property.map_or(false, |p| !is_local(f, p));
        let is_local_property = property.map_or(false, |p| is_local(f, p));
        let ignored = (self.ignore_property_declaration && is_property)
            || (self.ignore_local_variable_declaration && is_local_property)
            || (self.ignore_constant_declaration && is_property && property.map_or(false, |p| f.has_modifier(p, Soft::Const)))
            || (self.ignore_companion_object_property_declaration && is_property && in_companion == Some(true))
            || (self.ignore_annotation && in_annotation)
            || (self.ignore_hash_code_function && hash_code == Some(true))
            || (self.ignore_enums && in_enum_entry)
            || (self.ignore_named_argument && in_call && value_argument.map_or(false, |a| tree.k(a) == K::ValueArgument && is_named_arg(f, a)))
            || (self.ignore_ranges && self.part_of_range(f, parent))
            || (self.ignore_extension_functions && pk == K::DotQualified);
        if ignored {
            return;
        }

        // `fun f() = 42`, or a body that is nothing but `return 42`.
        if pk == K::Fun || (pk == K::Return && tree.parent_of(parent).map_or(false, |g| psi_child_count(f, g) == 1)) {
            return;
        }
        // A parameter's default value, in a function or constructor.
        if pk == K::ValueParameter {
            let owner = tree.parent_of(parent).and_then(|list| tree.parent_of(list)).map(|o| tree.k(o));
            if matches!(owner, Some(K::Fun) | Some(K::PrimaryConstructor) | Some(K::SecondaryConstructor)) {
                return;
            }
        }

        let minus = pk == K::Prefix && f.op_kind(parent) == T::Minus;
        let raw = if minus { f.text_str(parent) } else { f.text_str(n) };
        if let Some(number) = parse_as_double(raw) {
            if self.ignore_numbers.binary_search_by(|x| x.partial_cmp(&number).unwrap()).is_err() {
                out.node(f, n, "This expression contains a magic number. Consider defining it to a well named constant.");
            }
        }
    }
}

impl Rule {
    fn is_range(&self, f: &KtFile, binary: u32) -> bool {
        f.tree.k(binary) == K::Binary && (f.op_kind(binary) == T::Range || matches!(f.op_text(binary), b"downTo" | b"until" | b"step"))
    }

    fn part_of_range(&self, f: &KtFile, parent: u32) -> bool {
        match f.tree.k(parent) {
            K::Binary => self.is_range(f, parent),
            K::Prefix => f.op_kind(parent) == T::Minus && f.tree.parent_of(parent).map_or(false, |g| self.is_range(f, g)),
            _ => false,
        }
    }
}
