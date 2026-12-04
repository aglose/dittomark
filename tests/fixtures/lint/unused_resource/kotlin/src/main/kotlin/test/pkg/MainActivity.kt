package test.pkg

import android.app.Activity
import android.os.Bundle

annotation class Title(val id: Int)

/** Shows [R.string.in_kdoc]. */
@Title(R.string.in_annotation)
class MainActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val ids = intArrayOf(
            R.string.plain,
            test.pkg.R.string.qualified,
            other.pkg.R.string.other_package,
            R.string.`backticked`,
            R.string.`object`,
            R.string.receiver.inc(),
            R . string . spaced,
            R.string
                .spread,
            R.string.open,
            R.string.value,
            R.string.dotted_name,
            // A framework resource of the same name is not a use of ours.
            android.R.string.ok,
            R.color.plain,
            R.dimen.plain,
            R.integer.plain,
            R.bool.plain,
            R.array.plain,
            R.plurals.plain,
            R.fraction.plain,
            R.style.Plain_Dotted,
            R.style.Only_Underscore,
        )
        println("${R.string.in_template} R.string.in_string_literal $ids")
        // R.string.in_comment
        val reference = R.string::callable
        val safe = R?.string?.safe
        // Not R, and not a class of R.
        val a = Q.string.not_r
        val b = R.strings.wrong_class
        println("$reference $safe $a $b ${label()}")
    }

    private fun label(id: Int = R.string.in_default_argument) = getString(id)
}

object Q {
    object string {
        const val not_r = 0
    }
}
