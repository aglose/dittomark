import com.pinterest.ktlint.cli.reporter.checkstyle.CheckStyleReporter;
import com.pinterest.ktlint.cli.reporter.core.api.KtlintCliError;
import com.pinterest.ktlint.rule.engine.api.*;
import com.pinterest.ktlint.rule.engine.core.api.RuleProvider;
import com.pinterest.ktlint.rule.engine.core.api.editorconfig.RuleExecution;
import com.pinterest.ktlint.rule.engine.core.api.editorconfig.RuleExecutionEditorConfigPropertyKt;
import com.pinterest.ktlint.ruleset.standard.StandardRuleSetProvider;
import org.jetbrains.kotlin.com.intellij.lang.ASTNode;
import kotlin.Pair;
import kotlin.Unit;
import java.io.*;
import java.lang.reflect.Constructor;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;
import java.util.stream.*;

/**
 * Real ktlint 1.8.0 without its command line (whose clikt and mordant are not on this machine):
 * the rule engine with the standard rule set, reported by ktlint's own checkstyle reporter, as
 * `ktlint --reporter=checkstyle` does in check mode.
 *
 *   lint [--experimental] [--out FILE] PATH...   check .kt and .kts files (directories walked)
 *   format [--experimental] [--out FILE] FILE    format a single file and write to stdout or --out
 *   ast FILE...                                   print ktlint's AST: every node, leaves included
 *   leaves FILE...                                print its leaves as `greenlight dump --leaves` does
 *   rules                                         print every rule: id, experimental, official/
 *                                                 android_studio/intellij_idea defaults
 */
public class KtlintRun {
    public static void main(String[] args) throws Exception {
        String mode = args[0];
        boolean experimental = false;
        String out = null;
        List<Path> paths = new ArrayList<>();
        for (int i = 1; i < args.length; i++) {
            if (args[i].equals("--experimental")) experimental = true;
            else if (args[i].equals("--out")) out = args[++i];
            else paths.add(Paths.get(args[i]).toAbsolutePath().normalize());
        }
        Set<RuleProvider> providers = new StandardRuleSetProvider().getRuleProviders();
        EditorConfigOverride override = EditorConfigOverride.Companion.getEMPTY_EDITOR_CONFIG_OVERRIDE();
        if (experimental) {
            override = EditorConfigOverride.Companion.from(new Pair[] {
                new Pair<>(RuleExecutionEditorConfigPropertyKt.getEXPERIMENTAL_RULES_EXECUTION_PROPERTY(), RuleExecution.enabled) });
        }
        // KtLintRuleEngine(ruleProviders, editorConfigDefaults = EMPTY, editorConfigOverride,
        // isInvokedFromCli = true, fileSystem = default): the defaults through Kotlin's synthetic
        // constructor (bit 1: editorConfigDefaults, bit 4: fileSystem).
        Constructor<KtLintRuleEngine> c = KtLintRuleEngine.class.getConstructor(Set.class, EditorConfigDefaults.class,
            EditorConfigOverride.class, boolean.class, FileSystem.class, int.class, kotlin.jvm.internal.DefaultConstructorMarker.class);
        KtLintRuleEngine engine = c.newInstance(providers, null, override, true, null, (1 << 1) | (1 << 4), null);
        if (mode.equals("rules")) {
            // id, experimental, official code style only, only when enabled in .editorconfig,
            // the rules it must run after (":loaded" for ONLY_WHEN_RUN_AFTER_RULE_IS_LOADED_AND_ENABLED),
            // the .editorconfig properties it reads.
            for (RuleProvider p : providers.stream().sorted(Comparator.comparing(p -> p.getRuleId().getValue())).collect(Collectors.toList())) {
                var rule = p.createNewRuleInstance();
                boolean exp = rule instanceof com.pinterest.ktlint.rule.engine.core.api.Rule.Experimental;
                boolean official = rule instanceof com.pinterest.ktlint.rule.engine.core.api.Rule.OfficialCodeStyle;
                boolean onlyWhen = rule instanceof com.pinterest.ktlint.rule.engine.core.api.Rule.OnlyWhenEnabledInEditorconfig;
                String after = rule.getVisitorModifiers().stream()
                    .filter(m -> m instanceof com.pinterest.ktlint.rule.engine.core.api.Rule.VisitorModifier.RunAfterRule)
                    .map(m -> {
                        var r = (com.pinterest.ktlint.rule.engine.core.api.Rule.VisitorModifier.RunAfterRule) m;
                        return r.getRuleId().getValue() + (r.getMode().name().startsWith("ONLY_WHEN") ? ":loaded" : "");
                    }).sorted().collect(Collectors.joining(","));
                System.out.println(p.getRuleId().getValue() + "\t" + exp + "\t" + official + "\t" + onlyWhen + "\t" + after
                    + "\t" + rule.getUsesEditorConfigProperties().stream().map(x -> x.getName()).sorted().collect(Collectors.joining(",")));
            }
            return;
        }
        List<Path> files = new ArrayList<>();
        for (Path p : paths) {
            if (Files.isDirectory(p)) {
                try (Stream<Path> s = Files.walk(p)) {
                    s.filter(f -> Files.isRegularFile(f) && (f.toString().endsWith(".kt") || f.toString().endsWith(".kts"))).sorted().forEach(files::add);
                }
            } else files.add(p);
        }
        if (mode.equals("format")) {
            if (files.size() != 1) {
                System.err.println("format expects exactly one file");
                System.exit(2);
            }
            Path f = files.get(0);
            String formatted = engine.format(Code.Companion.fromFile(f.toFile()), (e, corrected) -> Unit.INSTANCE);
            if (out == null) {
                System.out.print(formatted);
            } else {
                Files.writeString(Paths.get(out), formatted, StandardCharsets.UTF_8);
            }
            return;
        }
        if (mode.equals("ast") || mode.equals("leaves")) {
            for (Path f : files) {
                ASTNode root;
                try {
                    root = engine.transformToAst(Code.Companion.fromFile(f.toFile()));
                } catch (Exception e) {
                    System.out.println("== " + f + "\n!! " + e.getClass().getSimpleName());
                    continue;
                }
                StringBuilder sb = new StringBuilder();
                if (mode.equals("ast")) {
                    // Several files: say which tree is whose.
                    if (files.size() > 1) sb.append("== ").append(f).append('\n');
                    dump(root, 0, sb);
                } else {
                    sb.append("== ").append(f).append('\n');
                    leaves(root, sb);
                }
                System.out.print(sb);
            }
            return;
        }
        PrintStream ps = out == null ? System.out : new PrintStream(new FileOutputStream(out), true, "UTF-8");
        CheckStyleReporter reporter = new CheckStyleReporter(ps);
        reporter.beforeAll();
        for (Path f : files) {
            String name = f.toString();
            reporter.before(name);
            List<KtlintCliError> errors = new ArrayList<>();
            try {
                engine.lint(Code.Companion.fromFile(f.toFile()), e -> {
                    errors.add(new KtlintCliError(e.getLine(), e.getCol(), e.getRuleId().getValue(), e.getDetail(),
                        e.getCanBeAutoCorrected() ? KtlintCliError.Status.LINT_CAN_BE_AUTOCORRECTED : KtlintCliError.Status.LINT_CAN_NOT_BE_AUTOCORRECTED));
                    return Unit.INSTANCE;
                });
            } catch (KtLintParseException e) {
                // The command line reports a file it cannot parse as one error with an empty rule id.
                errors.add(new KtlintCliError(e.getLine(), e.getCol(), "", "Not a valid Kotlin file (" + e.getMessage() + ")", KtlintCliError.Status.KOTLIN_PARSE_EXCEPTION));
            } catch (KtLintRuleException e) {
                errors.add(new KtlintCliError(e.getLine(), e.getCol(), "", "Internal Error (rule '" + e.getRuleId() + "') in " + name + " at position '" + e.getLine() + ":" + e.getCol() + ". Please create a ticket at https://github.com/pinterest/ktlint/issues and provide the source code that triggered an error.\n" + e.getCause(), KtlintCliError.Status.KTLINT_RULE_ENGINE_EXCEPTION));
            }
            for (KtlintCliError e : errors) reporter.onLintError(name, e);
            reporter.after(name);
        }
        reporter.afterAll();
        ps.flush();
    }

    static void dump(ASTNode n, int depth, StringBuilder sb) {
        for (int i = 0; i < depth; i++) sb.append("  ");
        sb.append(n.getElementType()).append(' ').append(n.getStartOffset()).append(' ').append(n.getStartOffset() + n.getTextLength());
        if (n.getFirstChildNode() == null) {
            sb.append(' ').append(quote(n.getText()));
        }
        sb.append('\n');
        for (ASTNode c = n.getFirstChildNode(); c != null; c = c.getTreeNext()) dump(c, depth + 1, sb);
    }

    /** The leaves, as `greenlight dump --leaves` prints them: a doc comment is one leaf. */
    static void leaves(ASTNode n, StringBuilder sb) {
        String type = n.getElementType().toString();
        boolean kdoc = type.equals("KDoc");
        if (n.getFirstChildNode() == null || kdoc) {
            if (n.getTextLength() == 0) return;
            String kind = kdoc ? "KDoc" : type.equals("WHITE_SPACE") ? "WHITE_SPACE" : type.equals("EOL_COMMENT") ? "EOL_COMMENT"
                : type.equals("BLOCK_COMMENT") ? "BLOCK_COMMENT" : type.equals("SHEBANG_COMMENT") ? "SHEBANG_COMMENT" : "TOKEN";
            sb.append(n.getStartOffset()).append(' ').append(n.getStartOffset() + n.getTextLength()).append(' ').append(kind)
                .append(' ').append(quote(n.getText())).append('\n');
            return;
        }
        for (ASTNode c = n.getFirstChildNode(); c != null; c = c.getTreeNext()) leaves(c, sb);
    }

    static String quote(String s) {
        StringBuilder b = new StringBuilder("\"");
        for (char ch : s.toCharArray()) {
            switch (ch) {
                case '\n': b.append("\\n"); break;
                case '\t': b.append("\\t"); break;
                case '\r': b.append("\\r"); break;
                case '"': b.append("\\\""); break;
                case '\\': b.append("\\\\"); break;
                default: b.append(ch);
            }
        }
        return b.append('"').toString();
    }
}
