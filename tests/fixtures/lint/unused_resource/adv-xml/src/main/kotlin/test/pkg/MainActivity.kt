package test.pkg

import android.app.Activity
import android.os.Bundle

class MainActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.main)
        val ids = intArrayOf(
            R.string.ent_used, R.string.alias, R.string.cdata_alias, R.string.markup,
            R.array.used_array, R.plurals.used_plural, R.color.chain_a, R.style.UsedStyle,
            R.string.v21_only, R.string.item_string,
        )
    }
}
