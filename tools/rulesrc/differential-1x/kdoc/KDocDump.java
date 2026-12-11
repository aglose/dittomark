import java.io.*;
import java.nio.charset.StandardCharsets;

// Dumps KDocLexer's tokens for each U+0001-separated comment read from stdin.
public class KDocDump {
    public static void main(String[] args) throws Exception {
        boolean shaded = args.length > 0 && args[0].equals("shaded");
        String all = new String(System.in.readAllBytes(), StandardCharsets.UTF_8);
        StringBuilder out = new StringBuilder();
        int n = 0;
        for (String c : all.split("\u0001", -1)) {
            if (c.isEmpty()) continue;
            out.append("#").append(n++).append("\n");
            Object lexer = Class.forName("org.jetbrains.kotlin.kdoc.lexer.KDocLexer").getDeclaredConstructor().newInstance();
            Class<?> lc = lexer.getClass();
            while (!lc.getName().endsWith(".Lexer")) {
                boolean found = false;
                for (Class<?> i : lc.getInterfaces()) { if (i.getName().endsWith(".Lexer")) { lc = i; found = true; break; } }
                if (found) break;
                lc = lc.getSuperclass();
            }
            lc.getMethod("start", CharSequence.class).invoke(lexer, c);
            java.lang.reflect.Method type = lc.getMethod("getTokenType");
            java.lang.reflect.Method s = lc.getMethod("getTokenStart");
            java.lang.reflect.Method e = lc.getMethod("getTokenEnd");
            java.lang.reflect.Method adv = lc.getMethod("advance");
            while (true) {
                Object t = type.invoke(lexer);
                if (t == null) break;
                out.append(t).append(' ').append(s.invoke(lexer)).append(' ').append(e.invoke(lexer)).append('\n');
                adv.invoke(lexer);
            }
        }
        System.out.print(out);
    }
}
