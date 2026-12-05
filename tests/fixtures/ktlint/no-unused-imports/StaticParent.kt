package fixture.staticparent

import android.text.TextUtils
import android.text.TextUtils.isEmpty
import android.text.TextUtils.join
import android.text.TextUtils.split
import java.util.Objects
import java.util.Objects.equals
import kotlin.math.abs

fun f() {
    TextUtils.isEmpty("")
    TextUtils.join(",", listOf())
    join(",", listOf())
    TextUtils.split("a", ",")
    x.split(",")
    Objects.equals(1, 2)
    abs(1)
}
