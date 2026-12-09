import com.android.tools.lint.LintCliClient;
import com.android.tools.lint.checks.ApiLookup;
import com.android.tools.lint.detector.api.ApiConstraint;
import java.io.BufferedReader;
import java.io.BufferedWriter;
import java.io.File;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.TreeSet;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * What lint's own ApiLookup answers for an api-versions.xml: every class, every member of every
 * class on the class itself and on each class that extends or implements it (two levels down),
 * and every cast to a supertype. One line a question:
 *
 *   C class | M class name desc | F class name | X from to
 *   then a tab-separated since, deprecated and removed ("-" for unknown), each as sdk:major.minor,…
 *
 * greenlight's reader is compared with it by the test `api_database_agrees_with_lint`
 * (GREENLIGHT_TEST_API_DUMP names the output; see docs/PORTING-LINT.md).
 *
 * Usage: java -cp <lint's jars> -DLINT_API_DATABASE=<api-versions.xml> ApiDump <api-versions.xml> <out>
 */
public class ApiDump {
    static String show(ApiConstraint c) {
        if (c == ApiConstraint.UNKNOWN) {
            return "-";
        }
        TreeSet<String> parts = new TreeSet<>();
        for (ApiConstraint.SdkApiConstraint s : c.getConstraints()) {
            parts.add(s.getSdk() + ":" + s.fromInclusive() + "." + s.fromInclusiveMinor());
        }
        return String.join(",", parts);
    }

    public static void main(String[] args) throws Exception {
        File xml = new File(args[0]);
        LintCliClient client = new LintCliClient("greenlight-api-dump");
        ApiLookup lookup = ApiLookup.get(client, null);
        if (lookup == null) {
            System.err.println("no API database");
            System.exit(1);
        }
        // The classes of the file: their supertypes and their own members.
        Map<String, List<String>> supers = new LinkedHashMap<>();
        Map<String, List<String>> members = new LinkedHashMap<>();
        Pattern tag = Pattern.compile("<(class|extends|implements|method|field) name=\"([^\"]*)\"");
        String current = null;
        try (BufferedReader in = Files.newBufferedReader(xml.toPath(), StandardCharsets.UTF_8)) {
            for (String line = in.readLine(); line != null; line = in.readLine()) {
                Matcher m = tag.matcher(line);
                if (!m.find()) {
                    continue;
                }
                String name = m.group(2).replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&");
                switch (m.group(1)) {
                    case "class":
                        current = name;
                        supers.put(current, new ArrayList<>());
                        members.put(current, new ArrayList<>());
                        break;
                    case "extends":
                    case "implements":
                        supers.get(current).add(name);
                        break;
                    default:
                        members.get(current).add(name);
                }
            }
        }
        try (BufferedWriter out = Files.newBufferedWriter(new File(args[1]).toPath(), StandardCharsets.UTF_8)) {
            for (String cls : supers.keySet()) {
                out.write("C " + cls + "\t" + show(lookup.getClassVersions(cls)) + "\t" + show(lookup.getClassDeprecatedInVersions(cls)) + "\t"
                        + show(lookup.getClassRemovedInVersions(cls)) + "\n");
                // Its own members, its supertypes' and theirs.
                List<String> from = new ArrayList<>();
                from.add(cls);
                for (String s : supers.get(cls)) {
                    from.add(s);
                    out.write("X " + cls + " " + s + "\t" + show(lookup.getValidCastVersions(cls, s)) + "\t-\t-\n");
                    List<String> above = supers.get(s);
                    if (above != null) {
                        from.addAll(above);
                        for (String a : above) {
                            out.write("X " + cls + " " + a + "\t" + show(lookup.getValidCastVersions(cls, a)) + "\t-\t-\n");
                        }
                    }
                }
                TreeSet<String> asked = new TreeSet<>();
                for (String owner : from) {
                    List<String> list = members.get(owner);
                    if (list != null) {
                        asked.addAll(list);
                    }
                }
                for (String member : asked) {
                    int paren = member.indexOf('(');
                    if (paren < 0) {
                        out.write("F " + cls + " " + member + "\t" + show(lookup.getFieldVersions(cls, member)) + "\t"
                                + show(lookup.getFieldDeprecatedInVersions(cls, member)) + "\t" + show(lookup.getFieldRemovedInVersions(cls, member)) + "\n");
                    } else {
                        String name = member.substring(0, paren);
                        String desc = member.substring(paren);
                        out.write("M " + cls + " " + name + " " + desc + "\t" + show(lookup.getMethodVersions(cls, name, desc)) + "\t"
                                + show(lookup.getMethodDeprecatedInVersions(cls, name, desc)) + "\t" + show(lookup.getMethodRemovedInVersions(cls, name, desc)) + "\n");
                    }
                }
            }
        }
    }
}
