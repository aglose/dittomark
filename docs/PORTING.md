# Porting a rule to lintel

A lintel rule reports what the detekt rule or Android lint issue of the same id reports: the same
findings, on the same lines and columns. A port is done when `lintel parity` says so, on real code.

## The shape of a rule

One file per rule, `src/rules/detekt/<rule_id_in_snake_case>.rs`, already generated with the rule's
id, rule set, default-on flag and default excludes. To implement it:

- set `IMPLEMENTED` to `true`;
- give `Rule` fields for its options, read them in `configure` with the same keys and defaults as
  the original (`cfg.int("allowedLines", 60)`, `cfg.bool(…)`, `cfg.str(…)`, `cfg.list(…)`), and
  make `Default` call `configure(&RuleConfig::empty())` so the defaults live in one place;
- name the node kinds it wants in `kinds()`, and do the work in `node(f, n, out)`, which is called
  once for every node of those kinds; or implement `file(f, out)` for a rule about lines, comments
  or the file as a whole;
- report with `out.node(f, n, msg)` (at the node's first token), `out.name(f, decl, msg)` (at a
  declaration's name), `out.tok(f, n, tok, msg)` or `out.at(n, byte_offset, msg)`.

`src/rules/detekt/magic_number.rs` is the worked example. Read it first.

Rules hold no per-file state: one instance serves every thread at once (`&self`). Anything a rule
needs to remember within a file it recomputes from the tree, which is cheap (see below).

Suppression is not the rule's business. `@Suppress("RuleId")`, detekt's `ignoreAnnotated` and
`ignoreFunction`, and per-rule `excludes`/`includes` are applied by the engine to whatever a rule
reports, using the node passed to `out`: pass the node the original passes to `Entity.from` /
`Entity.atName`, because that is the node whose ancestors are searched for annotations.

## The tree

`f.tree` is the file's syntax tree as flat arrays in pre-order. A node is a `u32` index.

    f.tree.k(n)                 its kind (K::Fun, K::Call, …)
    f.tree.parent_of(n)         Option<u32>
    f.tree.children(n)          iterator over direct children, in source order
    f.tree.child(n, K::X)       first direct child of a kind
    f.tree.first_child(n) / last_child(n)
    f.tree.descendants(n)       a Range<u32>: every node inside n, in source order
    f.tree.end[n]               one past n's last descendant (the next sibling, if any)
    f.tree.ancestor(n, &[K::A, K::B])   nearest enclosing node of one of these kinds
    f.text(n) / f.text_str(n)   its source text (bytes / &str), exactly as written
    f.span(n)                   (start, end) byte offsets
    f.start_line(n) / f.end_line(n)     1-based lines
    f.tok_range(n)              its tokens, as a range of token indices
    f.tok(i)                    a token: .kind (T::Plus, T::Ident, …), .start, .end, .soft(), .nl_before()
    f.tok_text(i)               a token's text
    f.own_token(n, T::X)        first token of a kind that is n's own (not inside a child)
    f.name(decl)                a declaration's name, without backticks (None if anonymous)
    f.name_node(decl)           its K::Name node
    f.has_modifier(decl, Soft::Private)   a modifier keyword on a declaration
    f.annotations(decl)         its K::AnnotationEntry nodes;  f.annotation_name(entry) -> b"Composable"
    f.has_annotation(decl, &[b"Composable"])
    f.op(n) / f.op_kind(n) / f.op_text(n)   the operator of a Binary/Prefix/Postfix/IsExpr/BinaryWithType
    f.lexed.comments            every comment: .start, .end, .kind (Line, Block, KDoc)
    f.lexed.line_starts         byte offset of each line; f.lexed.line_of(offset)

A subtree is a contiguous slice, so "count the `if`s in this function" is a loop over
`f.tree.descendants(fun)` comparing one-byte kinds. Prefer that to recursion.

`src/rules/psi.rs` (in the prelude) has the questions rules keep asking, named as PSI names them:
`is_local`, `is_top_level`, `non_strict_parent`, `strict_parent`, `is_override`, `value_params`,
`receiver_type`, `return_type`, `declared_type`, `body_block`, `body_expression`, `initializer`,
`is_expression`, `is_interface`, `is_enum`, `is_companion`, `members`, `statements`, `callee_name`,
`value_args`, `arg_expression`, `is_named_arg`, `qualified_parts`, `deparenthesize`, `psi_start`,
`line_span`, `plain_string`, `psi_child_count`, `is_call_element`.

## How the tree maps to the Kotlin compiler's PSI

The kinds are the compiler's element types under shorter names, nested the same way, so a rule
written against PSI ports line by line. `lintel dump File.kt` prints a file's tree; use it.

| PSI | lintel |
| --- | --- |
| `KtFile` | `K::File` (children: `FileAnnotationList`?, `PackageDirective`?, `ImportList`?, declarations) |
| `KtClass` (class or interface) | `K::Class`; `is_interface(f, n)`, `is_enum(f, n)`, `f.has_modifier(n, Soft::Data)` |
| `KtObjectDeclaration` | `K::ObjectDeclaration` (also the node inside an `ObjectLiteral`, as in PSI) |
| `KtNamedFunction` (named, or anonymous `fun (…)`) | `K::Fun` |
| `KtProperty` | `K::Property`; `is_local(f, n)` |
| `KtDestructuringDeclaration` / `…Entry` | `K::DestructuringDeclaration` / `K::DestructuringEntry` |
| `KtTypeAlias` | `K::TypeAlias` |
| `KtPrimaryConstructor` / `KtSecondaryConstructor` | `K::PrimaryConstructor` / `K::SecondaryConstructor` |
| `KtClassInitializer` | `K::ClassInitializer` (child: `Block`) |
| `KtEnumEntry` | `K::EnumEntry` (children: `ModifierList`?, `Name`, `ValueArgumentList`?, `ClassBody`?) |
| `KtPropertyAccessor` | `K::PropertyAccessor`; getter or setter by `f.own_token`'s soft keyword (`Soft::Get`/`Soft::Set`) |
| `KtPropertyDelegate` | `K::PropertyDelegate` |
| `KtClassBody` | `K::ClassBody` |
| `KtModifierList` | `K::ModifierList` (children: annotation entries; the modifier keywords are its own tokens) |
| `KtAnnotationEntry` / `KtAnnotation` (`@[…]`) | `K::AnnotationEntry` / `K::Annotation` |
| `KtParameterList` / `KtParameter` | `K::ValueParameterList` / `K::ValueParameter` (functions, constructors, lambdas, `catch`, `for`, setters, function types) |
| `KtTypeParameterList` / `KtTypeParameter` | `K::TypeParameterList` / `K::TypeParameter` |
| `KtTypeConstraintList` / `KtTypeConstraint` | `K::TypeConstraintList` / `K::TypeConstraint` |
| `KtSuperTypeList`, `KtSuperTypeCallEntry`, `KtSuperTypeEntry`, `KtDelegatedSuperTypeEntry` | the same names |
| `KtTypeReference`, `KtUserType`, `KtNullableType`, `KtFunctionType`, `KtDynamicType` | the same names |
| `KtTypeArgumentList` / `KtTypeProjection` | the same names |
| `KtBlockExpression` | `K::Block` |
| `KtIfExpression` | `K::If` (children: `Condition`, `Then`, `Else`?, each wrapping one expression, as PSI's container nodes do) |
| `KtWhenExpression` / `KtWhenEntry` | `K::When` (children: subject?, entries) / `K::WhenEntry` (children: conditions, `WhenGuard`?, body) |
| `KtWhenConditionWithExpression` / `…InRange` / `…IsPattern` | `K::WhenConditionExpr` / `K::WhenConditionInRange` / `K::WhenConditionIsPattern`; an `else` entry has no condition child |
| `KtForExpression` | `K::For` (children: `ValueParameter`, `LoopRange`, `Body`) |
| `KtWhileExpression` / `KtDoWhileExpression` | `K::While` (`Condition`, `Body`) / `K::DoWhile` (`Body`, `Condition`) |
| `KtTryExpression`, `KtCatchClause`, `KtFinallySection` | `K::Try` (children: `Block`, `Catch`…, `Finally`?), `K::Catch` (`ValueParameterList`, `Block`), `K::Finally` (`Block`) |
| `KtReturnExpression`, `KtThrowExpression`, `KtBreakExpression`, `KtContinueExpression` | `K::Return`, `K::Throw`, `K::Break`, `K::Continue` (a label is a `LabelQualifier` child) |
| `KtBinaryExpression` | `K::Binary` (children: left, `OperationRef`, right) |
| `KtBinaryExpressionWithTypeRHS` (`as`, `as?`) | `K::BinaryWithType` (expr, `OperationRef`, `TypeReference`) |
| `KtIsExpression` | `K::IsExpr` (expr, `OperationRef`, `TypeReference`) |
| `KtPrefixExpression` / `KtPostfixExpression` | `K::Prefix` (`OperationRef`, expr) / `K::Postfix` (expr, `OperationRef`) |
| `KtOperationReferenceExpression` | `K::OperationRef`; use `f.op_kind(n)` / `f.op_text(n)` on the parent |
| `KtCallExpression` | `K::Call` (children: callee, `TypeArgumentList`?, `ValueArgumentList`?, `LambdaArgument`…) |
| `KtDotQualifiedExpression` / `KtSafeQualifiedExpression` | `K::DotQualified` / `K::SafeQualified` (receiver, selector) |
| `KtArrayAccessExpression` | `K::ArrayAccess` (array, `Indices`) |
| `KtValueArgumentList` / `KtValueArgument` / `KtValueArgumentName` | the same names |
| `KtLambdaArgument` | `K::LambdaArgument` (it is a `KtValueArgument` too: treat it as one where PSI would) |
| `KtLambdaExpression` > `KtFunctionLiteral` | `K::Lambda` > `K::FunctionLiteral` (children: `ValueParameterList`?, `Block`) |
| `KtParenthesizedExpression` | `K::Parenthesized` |
| `KtStringTemplateExpression` | `K::StringTemplate`; entries `LiteralStringEntry`, `EscapeStringEntry`, `ShortTemplateEntry` (`$x`), `LongTemplateEntry` (`${…}`) |
| `KtConstantExpression` | `K::IntConst`, `K::FloatConst`, `K::BoolConst`, `K::CharConst`, `K::Null` |
| `KtNameReferenceExpression` (`KtSimpleNameExpression`) | `K::NameRef` |
| `KtThisExpression` / `KtSuperExpression` | `K::This` / `K::Super` |
| `KtObjectLiteralExpression` | `K::ObjectLiteral` (child: `ObjectDeclaration`) |
| `KtCallableReferenceExpression` / `KtClassLiteralExpression` | `K::CallableRef` / `K::ClassLiteral` |
| `KtLabeledExpression` / `KtAnnotatedExpression` | `K::Labeled` / `K::Annotated` |
| `KtCollectionLiteralExpression` | `K::CollectionLiteral` |
| `KtImportDirective`, `KtPackageDirective` | `K::ImportDirective`, `K::PackageDirective`: read their text; an alias is a `Name` child |

Where lintel's tree differs from PSI, and what to do about it:

- **Names are nodes.** A declaration's name is a `K::Name` child; in PSI it is a leaf, not a
  child. When a rule counts PSI children (`element.children.size`), use `psi_child_count(f, n)`.
- **Leaves are tokens, not nodes.** Keywords, punctuation and whitespace are not in the tree.
  Find a keyword with `f.own_token(n, T::Val)`; walk tokens with `f.tok_range(n)`.
- **Comments are not in the tree** but are bound to declarations in PSI: a declaration's text
  starts at its KDoc, or at the plain comments directly above it. `Entity.from(declaration)`
  therefore reports at the comment. Use `psi_start(f, decl)` for that offset
  (`out.at(decl, psi_start(f, decl), msg)`); `Entity.atName(decl)` is `out.name(f, decl, msg)`.
  For "the last child is a comment"-style checks, look in `f.lexed.comments` by offset.
- `KtSecondaryConstructor` always has a `KtConstructorDelegationCall` in PSI, empty when the
  source has none; here `ConstructorDelegationCall` exists only when written.
- `KtFile` always has a package directive and an import list in PSI, empty when absent; here
  they exist only when written.
- An annotation entry's callee is `KtConstructorCalleeExpression > KtTypeReference` in PSI; here
  the `TypeReference` is the entry's direct child. Likewise a `SuperTypeCallEntry`.
- An enum entry's arguments hang off `KtInitializerList > KtSuperTypeCallEntry` in PSI; here the
  `ValueArgumentList` is the entry's direct child.
- `this`/`super` have an inner name reference in PSI; here they are leaves (plus a
  `LabelQualifier` child for `this@Outer`).
- A `.kts` script is `KtScript > KtBlockExpression` in PSI; here its statements are the file's
  children.
- `isLocal`, `isTopLevel`, `isOverride()` and friends are functions in `psi.rs`, not node kinds.

If the tree is wrong for some code (not merely different from PSI in a way listed above), that is
a parser bug: say so in your report, with the smallest source that shows it. Do not work around
it in a rule.

## Checking a port

Build, then compare with what detekt itself reported on real code:

    cargo build --release
    ./target/release/lintel parity <project> --all-rules --only RuleA,RuleB \
        --include '<globs the oracle was run on>' --detekt-report <oracle.xml> --examples

The table lists, per rule, the findings both tools made, the ones only detekt made (`missed`) and
the ones only lintel made (`extra`), with examples of each as `file:line:col`. `col ok` counts the
matches that also agree on the column. The goal is `missed = 0`, `extra = 0`, and `col ok = both`.

Read the original's source for every branch, including its helper functions and the options it
honours; then read the examples that differ and find out why. Typical causes: an option's default,
which node the finding is reported at (name, declaration start including comments, a keyword), a
PSI class that covers more node kinds than its name suggests (`KtNamedFunction` is also an
anonymous function; `KtValueArgument` is also a lambda argument; `KtObjectDeclaration` is also the
inside of an object literal; `KtCallElement` is also an annotation entry and a supertype call), or
a count that includes or excludes a nested element.

Reproduce the original exactly, quirks included, and say in a comment what the quirk is. A rule
that reports what detekt "should" report is a different rule.

A rule the code under test never triggers proves nothing. For those, write small Kotlin files that
do trigger it (the original's own tests are the best source of cases), run detekt's CLI on them to
get an oracle, and compare the same way.

### The commands

The project oracles (detekt 2.0.0-alpha.7, every rule on, default options, no type resolution):

    S=/private/tmp/claude-501/s/745839119948/scratchpad
    # HomeSafe: 1,273 files, 32,059 findings
    ./target/debug/lintel parity /Users/aglose/AndroidStudioProjects/HomeSafe --all-rules \
        --include '*/src/**/*.kt,features/*/src/**/*.kt' \
        --detekt-report $S/oracle/homesafe-detekt-all.xml --only RuleA,RuleB --examples
    # Element X: 4,400 files, 25,266 findings
    ./target/debug/lintel parity $S/oss/element-x-android --all-rules \
        --exclude 'tools/**,**/build/**' \
        --detekt-report $S/oracle/elementx-detekt-all.xml --only RuleA,RuleB --examples

Both source trees are read-only: never write into them.

A fixture, for a rule (or a branch of one) the projects never trigger. Keep it in the crate, with
detekt's own report beside it:

    mkdir -p tests/fixtures/detekt/RuleA && cd tests/fixtures/detekt/RuleA
    # write Cases.kt (and more files if the rule is about files); config.yml only if a
    # non-default option is under test
    JAVA=/Users/aglose/.gradle/jdks/eclipse_adoptium-21-aarch64-os_x.2/jdk-21.0.6+7/Contents/Home/bin/java
    $JAVA -jar $S/tools/detekt-cli-2.0.0-alpha.7-all.jar --input "$PWD" --all-rules --base-path "$PWD" \
        --report checkstyle:"$PWD/expected.xml" --fail-on-severity Never      # add: --config config.yml

    # from the crate root
    ./target/debug/lintel parity tests/fixtures/detekt/RuleA --all-rules --only RuleA \
        --detekt-report tests/fixtures/detekt/RuleA/expected.xml --examples   # add: --detekt-config …/config.yml

The table also counts matching messages (`msg ok`): port the message text exactly, including
what detekt interpolates into it.

detekt's own tests for a rule are in the detekt source next to the rule
(`…/src/test/kotlin/…/<Rule>Spec.kt`): the best source of cases, both the ones that must report
and the ones that must not.

`cargo` is at `/opt/homebrew/opt/rustup/bin`; `cargo build` (the dev profile) is all a port
needs.
