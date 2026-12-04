package test.pkg;

import android.app.Activity;
import android.os.Bundle;
import static test.pkg.R.string.java_static_import;
import static test.pkg.R.dimen.*;

/** Uses {@link R.string#java_in_javadoc} and R.string.java_in_javadoc. */
public class MainActivity extends Activity {
    @interface Title { int value(); }

    @Title(R.string.java_in_annotation)
    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        int[] ids = {
            R.string.java_plain,
            test.pkg.R.string.java_qualified,
            other.R.string.java_other_package,
            java_static_import,
            java_dimen,
            R . string . java_spaced,
            R.color.java_color,
            R.style.Java_Style,
            R.style.Java_Dotted,
            R.styleable.JavaView_java_attr,
            android.R.string.ok,
        };
        // R.string.java_in_comment
        /* R.string.java_in_block_comment */
        String s = "R.string.java_in_string";
        char c = 'R'; int x = R.string.java_in_char_context;
        String tb = """
            R.string.java_text_block
            """;
        int u = R.string.java_after_unicode_escape;
    }
}
