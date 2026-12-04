import org.jetbrains.kotlin.lexer.KotlinLexer;
import org.jetbrains.kotlin.lexer.KtTokens;
public class KotlinIdentifierTables {
    static boolean single(KotlinLexer lx, String s) {
        lx.start(s);
        if (lx.getTokenType() != KtTokens.IDENTIFIER) return false;
        if (lx.getTokenEnd() != s.length()) return false;
        return true;
    }
    public static void main(String[] a) {
        KotlinLexer lx = new KotlinLexer();
        StringBuilder start = new StringBuilder(), part = new StringBuilder();
        int[] prev = {-1, -1}; int[] from = {0, 0};
        for (int cp = 0x80; cp <= 0x110000; cp++) {
            boolean s = false, p = false;
            if (cp <= 0x10FFFF && !(cp >= 0xD800 && cp <= 0xDFFF)) {
                String c = new String(Character.toChars(cp));
                s = single(lx, c);
                p = single(lx, "a" + c);
            }
            boolean[] v = {s, p};
            StringBuilder[] out = {start, part};
            for (int k = 0; k < 2; k++) {
                int b = v[k] ? 1 : 0;
                if (b != prev[k]) {
                    if (prev[k] == 1) out[k].append(String.format("(0x%x, 0x%x), ", from[k], cp - 1));
                    from[k] = cp; prev[k] = b;
                }
            }
        }
        System.out.println("START " + start);
        System.out.println("PART " + part);
        // whitespace / misc
        for (int cp : new int[]{0xa0, 0x2028, 0xfeff, 0x0b, 0x0c, 0x1c, 0x200b}) {
            lx.start("a" + new String(Character.toChars(cp)) + "b");
            lx.advance();
            System.out.println(String.format("%x -> %s", cp, lx.getTokenType()));
        }
        for (String s : new String[]{";;", "a;;b", "?.", "$x", "\"$x\"", "\"\"\"a\nb\"\"\"", "\"\"\"a\n\nb $c\"\"\"", "a!!", "a?:b", "x as? y", "l@ {", "@l", "return@l"}) {
            lx.start(s);
            StringBuilder sb = new StringBuilder(s.replace("\n","\\n") + " =>");
            while (lx.getTokenType() != null) { sb.append(' ').append(lx.getTokenType()).append('[').append(s.substring(lx.getTokenStart(), lx.getTokenEnd()).replace("\n","\\n")).append(']'); lx.advance(); }
            System.out.println(sb);
        }
    }
}
