import com.intellij.lang.ASTNode;
import com.intellij.openapi.Disposable;
import com.intellij.openapi.util.Disposer;
import com.intellij.openapi.project.Project;
import com.intellij.psi.*;
import com.intellij.psi.impl.PsiFileFactoryImpl;
import com.intellij.psi.tree.IElementType;
import org.jetbrains.kotlin.cli.jvm.compiler.*;
import org.jetbrains.kotlin.config.*;
import org.jetbrains.kotlin.cli.common.CLIConfigurationKeys;
import org.jetbrains.kotlin.cli.common.messages.MessageCollector;
import org.jetbrains.kotlin.psi.*;
import org.jetbrains.kotlin.idea.KotlinLanguage;
import com.intellij.testFramework.LightVirtualFile;
import java.nio.file.*;
import java.nio.charset.StandardCharsets;
import java.util.*;

/** Dump the Kotlin compiler's PSI for files in greenlight's `dump` format (raw PSI names with -raw). */
public class PsiDump {
    static boolean raw = false;
    static String text;
    static int[] lineStarts;

    public static void main(String[] args) throws Exception {
        Disposable d = Disposer.newDisposable();
        CompilerConfiguration cfg = new CompilerConfiguration();
        cfg.put(CommonConfigurationKeys.MESSAGE_COLLECTOR_KEY, MessageCollector.Companion.getNONE());
        KotlinCoreEnvironment env = KotlinCoreEnvironment.createForProduction(d, cfg, EnvironmentConfigFiles.JVM_CONFIG_FILES);
        Project project = env.getProject();
        PsiFileFactory factory = PsiFileFactory.getInstance(project);
        List<String> files = new ArrayList<>();
        String outDir = null;
        for (int i = 0; i < args.length; i++) {
            if (args[i].equals("-raw")) raw = true;
            else if (args[i].equals("-out")) outDir = args[++i];
            else if (args[i].equals("-list")) files.addAll(Files.readAllLines(Paths.get(args[++i])));
            else files.add(args[i]);
        }
        for (String path : files) {
            String src = new String(Files.readAllBytes(Paths.get(path)), StandardCharsets.UTF_8);
            if (src.startsWith("﻿")) src = src.substring(1);
            src = src.replace("\r\n", "\n").replace('\r', '\n');
            text = src;
            String name = Paths.get(path).getFileName().toString();
            LightVirtualFile vf = new LightVirtualFile(name, KotlinLanguage.INSTANCE, src);
            PsiFile file = ((PsiFileFactoryImpl) factory).trySetupPsiForFile(vf, KotlinLanguage.INSTANCE, true, false);
            List<Integer> ls = new ArrayList<>();
            ls.add(0);
            for (int i = 0; i < src.length(); i++) if (src.charAt(i) == '\n') ls.add(i + 1);
            lineStarts = ls.stream().mapToInt(Integer::intValue).toArray();
            StringBuilder sb = new StringBuilder();
            dump(file.getNode(), 0, sb);
            if (outDir != null) {
                Path o = Paths.get(outDir, path.replaceAll("^/+", "") + ".psi");
                Files.createDirectories(o.getParent());
                Files.write(o, sb.toString().getBytes(StandardCharsets.UTF_8));
            } else {
                System.out.print(sb);
            }
        }
        Disposer.dispose(d);
    }

    static boolean trivia(ASTNode n) {
        return n instanceof PsiWhiteSpace || n.getPsi() instanceof PsiWhiteSpace || n.getPsi() instanceof PsiComment
            || n.getElementType().toString().equals("KDoc");
    }

    // First and last non-trivia leaf offsets.
    static int[] span(ASTNode n) {
        int s = -1, e = -1;
        Deque<ASTNode> st = new ArrayDeque<>();
        // iterative leaf walk
        List<ASTNode> leaves = new ArrayList<>();
        collect(n, leaves);
        for (ASTNode l : leaves) { if (s < 0) s = l.getStartOffset(); e = l.getStartOffset() + l.getTextLength(); }
        if (s < 0) {
            // empty: position of the next non-trivia leaf after it
            int off = n.getStartOffset() + n.getTextLength();
            ASTNode cur = n;
            ASTNode next = null;
            while (cur != null && next == null) {
                ASTNode sib = cur.getTreeNext();
                while (sib != null) {
                    List<ASTNode> l2 = new ArrayList<>();
                    collect(sib, l2);
                    if (!l2.isEmpty()) { next = l2.get(0); break; }
                    sib = sib.getTreeNext();
                }
                cur = cur.getTreeParent();
            }
            off = next != null ? next.getStartOffset() : text.length();
            return new int[]{off, off};
        }
        return new int[]{s, e};
    }

    static void collect(ASTNode n, List<ASTNode> out) {
        if (trivia(n)) return;
        ASTNode c = n.getFirstChildNode();
        if (c == null) {
            if (n.getTextLength() > 0) out.add(n);
            return;
        }
        for (; c != null; c = c.getTreeNext()) collect(c, out);
    }

    static String lineCol(int off) {
        int lo = 0, hi = lineStarts.length - 1;
        while (lo < hi) { int mid = (lo + hi + 1) / 2; if (lineStarts[mid] <= off) lo = mid; else hi = mid - 1; }
        return (lo + 1) + ":" + (off - lineStarts[lo] + 1);
    }

    static String quote(String t) {
        StringBuilder sb = new StringBuilder("\"");
        int count = 0;
        for (int i = 0; i < t.length() && count < 60; ) {
            int cp = t.codePointAt(i);
            i += Character.charCount(cp);
            count++;
            if (cp == '\n') cp = ' ';
            if (cp == '"') sb.append("\\\"");
            else if (cp == '\\') sb.append("\\\\");
            else if (cp == '\t') sb.append("\\t");
            else if (cp == '\r') sb.append("\\r");
            else if (cp < 0x20 || cp == 0x7f) sb.append(String.format("\\u{%x}", cp));
            else sb.appendCodePoint(cp);
        }
        return sb.append('"').toString();
    }

    static void line(String kind, int start, int end, int depth, StringBuilder sb) {
        for (int i = 0; i < depth; i++) sb.append("  ");
        sb.append(kind).append(' ').append(lineCol(start)).append(' ').append(quote(text.substring(start, end))).append('\n');
    }

    static final Map<String, String> MAP = new HashMap<>();
    static {
        String[] m = {
            "FILE_ANNOTATION_LIST","FileAnnotationList", "PACKAGE_DIRECTIVE","PackageDirective", "IMPORT_LIST","ImportList",
            "IMPORT_DIRECTIVE","ImportDirective", "CLASS","Class", "OBJECT_DECLARATION","ObjectDeclaration", "FUN","Fun",
            "PROPERTY","Property", "DESTRUCTURING_DECLARATION","DestructuringDeclaration",
            "DESTRUCTURING_DECLARATION_ENTRY","DestructuringEntry", "TYPEALIAS","TypeAlias",
            "PRIMARY_CONSTRUCTOR","PrimaryConstructor", "SECONDARY_CONSTRUCTOR","SecondaryConstructor",
            "CONSTRUCTOR_DELEGATION_CALL","ConstructorDelegationCall", "CLASS_INITIALIZER","ClassInitializer",
            "ENUM_ENTRY","EnumEntry", "PROPERTY_ACCESSOR","PropertyAccessor", "PROPERTY_DELEGATE","PropertyDelegate",
            "CLASS_BODY","ClassBody", "MODIFIER_LIST","ModifierList", "ANNOTATION_ENTRY","AnnotationEntry",
            "ANNOTATION","Annotation", "CONTEXT_RECEIVER_LIST","ContextReceiverList", "CONTEXT_PARAMETER_LIST","ContextReceiverList",
            "TYPE_PARAMETER_LIST","TypeParameterList", "TYPE_PARAMETER","TypeParameter",
            "TYPE_CONSTRAINT_LIST","TypeConstraintList", "TYPE_CONSTRAINT","TypeConstraint",
            "VALUE_PARAMETER_LIST","ValueParameterList", "VALUE_PARAMETER","ValueParameter",
            "SUPER_TYPE_LIST","SuperTypeList", "SUPER_TYPE_CALL_ENTRY","SuperTypeCallEntry", "SUPER_TYPE_ENTRY","SuperTypeEntry",
            "DELEGATED_SUPER_TYPE_ENTRY","DelegatedSuperTypeEntry", "TYPE_REFERENCE","TypeReference", "USER_TYPE","UserType",
            "NULLABLE_TYPE","NullableType", "FUNCTION_TYPE","FunctionType", "FUNCTION_TYPE_RECEIVER","FunctionTypeReceiver",
            "DYNAMIC_TYPE","DynamicType", "INTERSECTION_TYPE","IntersectionType", "TYPE_ARGUMENT_LIST","TypeArgumentList",
            "TYPE_PROJECTION","TypeProjection", "BLOCK","Block", "IF","If", "CONDITION","Condition", "THEN","Then", "ELSE","Else",
            "WHEN","When", "WHEN_ENTRY","WhenEntry", "WHEN_CONDITION_WITH_EXPRESSION","WhenConditionExpr",
            "WHEN_CONDITION_IN_RANGE","WhenConditionInRange", "WHEN_CONDITION_IS_PATTERN","WhenConditionIsPattern",
            "WHEN_ENTRY_GUARD","WhenGuard", "FOR","For", "WHILE","While", "DO_WHILE","DoWhile", "LOOP_RANGE","LoopRange",
            "BODY","Body", "TRY","Try", "CATCH","Catch", "FINALLY","Finally", "RETURN","Return", "THROW","Throw", "BREAK","Break",
            "CONTINUE","Continue", "BINARY_EXPRESSION","Binary", "BINARY_WITH_TYPE","BinaryWithType", "IS_EXPRESSION","IsExpr",
            "PREFIX_EXPRESSION","Prefix", "POSTFIX_EXPRESSION","Postfix", "CALL_EXPRESSION","Call",
            "DOT_QUALIFIED_EXPRESSION","DotQualified", "SAFE_ACCESS_EXPRESSION","SafeQualified",
            "ARRAY_ACCESS_EXPRESSION","ArrayAccess", "INDICES","Indices", "VALUE_ARGUMENT_LIST","ValueArgumentList",
            "VALUE_ARGUMENT","ValueArgument", "VALUE_ARGUMENT_NAME","ValueArgumentName", "LAMBDA_ARGUMENT","LambdaArgument",
            "LAMBDA_EXPRESSION","Lambda", "PARENTHESIZED","Parenthesized", "STRING_TEMPLATE","StringTemplate",
            "LITERAL_STRING_TEMPLATE_ENTRY","LiteralStringEntry", "ESCAPE_STRING_TEMPLATE_ENTRY","EscapeStringEntry",
            "SHORT_STRING_TEMPLATE_ENTRY","ShortTemplateEntry", "LONG_STRING_TEMPLATE_ENTRY","LongTemplateEntry",
            "INTEGER_CONSTANT","IntConst", "FLOAT_CONSTANT","FloatConst", "BOOLEAN_CONSTANT","BoolConst",
            "CHARACTER_CONSTANT","CharConst", "NULL","Null", "REFERENCE_EXPRESSION","NameRef", "THIS_EXPRESSION","This",
            "SUPER_EXPRESSION","Super", "OBJECT_LITERAL","ObjectLiteral", "CALLABLE_REFERENCE_EXPRESSION","CallableRef",
            "CLASS_LITERAL_EXPRESSION","ClassLiteral", "LABELED_EXPRESSION","Labeled", "ANNOTATED_EXPRESSION","Annotated",
            "COLLECTION_LITERAL_EXPRESSION","CollectionLiteral", "OPERATION_REFERENCE","OperationRef",
            "LABEL_QUALIFIER","LabelQualifier", "FUNCTION_LITERAL","FunctionLiteral", "ERROR_ELEMENT","Error",
            "SCRIPT","Script", "SCRIPT_INITIALIZER","ScriptInitializer", "CONTRACT_EFFECT_LIST","ContractEffectList",
            "CONTRACT_EFFECT","ContractEffect", "COMPANION_BLOCK","CompanionBlock",
        };
        for (int i = 0; i < m.length; i += 2) MAP.put(m[i], m[i + 1]);
    }
    // Wrappers greenlight leaves out: their children go to the parent.
    static final Set<String> FLATTEN = new HashSet<>(Arrays.asList(
        "CONSTRUCTOR_CALLEE", "INITIALIZER_LIST", "CONTEXT_RECEIVER", "LABEL", "ANNOTATION_TARGET", "IMPORT_ALIAS",
        "CONSTRUCTOR_DELEGATION_REFERENCE", "STRING_INTERPOLATION_PREFIX"));

    static void dumpErrors(ASTNode n, int depth, StringBuilder sb) {
        if (n.getPsi() instanceof PsiErrorElement) { dump(n, depth, sb); return; }
        for (ASTNode c = n.getFirstChildNode(); c != null; c = c.getTreeNext()) dumpErrors(c, depth, sb);
    }

    static void dump(ASTNode n, int depth, StringBuilder sb) {
        String type = n.getElementType().toString();
        if (n.getPsi() instanceof PsiErrorElement) type = "ERROR_ELEMENT";
        if (trivia(n)) return;
        if (n.getFirstChildNode() == null && !(n.getPsi() instanceof PsiErrorElement) && !(n.getPsi() instanceof KtElement)) {
            // a leaf token; a declaration's name is a node in greenlight
            PsiElement parent = n.getTreeParent() == null ? null : n.getTreeParent().getPsi();
            if (!raw && parent instanceof PsiNameIdentifierOwner && ((PsiNameIdentifierOwner) parent).getNameIdentifier() == n.getPsi()) {
                int[] sp = span(n);
                line("Name", sp[0], sp[1], depth, sb);
            } else if (!raw && parent instanceof KtImportAlias && type.equals("IDENTIFIER")) {
                int[] sp = span(n);
                line("Name", sp[0], sp[1], depth, sb);
            }
            return;
        }
        if (!raw && type.equals("CONSTRUCTOR_CALLEE") && span(n)[0] == span(n)[1]) return; // an enum entry's fake callee
        String kind;
        if (n.getTreeParent() == null) kind = "File";
        else if (raw) kind = type;
        else {
            if (FLATTEN.contains(type) || (type.equals("SUPER_TYPE_CALL_ENTRY") && n.getTreeParent().getElementType().toString().equals("INITIALIZER_LIST"))
                    || (type.equals("REFERENCE_EXPRESSION") && n.getTreeParent() != null
                    && (n.getTreeParent().getElementType().toString().equals("THIS_EXPRESSION")
                        || n.getTreeParent().getElementType().toString().equals("SUPER_EXPRESSION")))) {
                for (ASTNode c = n.getFirstChildNode(); c != null; c = c.getTreeNext()) dump(c, depth, sb);
                return;
            }
            kind = MAP.get(type);
            if (kind == null) kind = "?" + type;
            if ((type.equals("PACKAGE_DIRECTIVE") || type.equals("IMPORT_LIST")) && span(n)[0] == span(n)[1]) return;
            if (type.equals("CONSTRUCTOR_DELEGATION_CALL") && span(n)[0] == span(n)[1]) return;
        }
        int[] sp = span(n);
        line(kind, sp[0], sp[1], depth, sb);
        if (!raw && (type.equals("PACKAGE_DIRECTIVE"))) {
            // greenlight reads the name from the text; only a modifier list and errors are nodes
            for (ASTNode c = n.getFirstChildNode(); c != null; c = c.getTreeNext()) {
                if (c.getElementType().toString().equals("MODIFIER_LIST")) dump(c, depth + 1, sb);
                else dumpErrors(c, depth + 1, sb);
            }
            return;
        }
        if (!raw && type.equals("IMPORT_DIRECTIVE")) {
            // only the alias name
            for (ASTNode c = n.getFirstChildNode(); c != null; c = c.getTreeNext())
                if (c.getElementType().toString().equals("IMPORT_ALIAS")) dump(c, depth + 1, sb);
            return;
        }
        for (ASTNode c = n.getFirstChildNode(); c != null; c = c.getTreeNext()) dump(c, depth + 1, sb);
    }
}
