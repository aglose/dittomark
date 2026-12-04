package other

import android.R
import android.widget.*

fun c(pkg: String) {
    RemoteViews(pkg, R.layout.simple_list_item_1)
    RemoteViews(pkg, test.pkg.R.layout.bad)
}
