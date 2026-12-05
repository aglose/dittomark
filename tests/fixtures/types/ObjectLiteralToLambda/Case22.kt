package c22

import java.util.Enumeration
val a = object : Enumeration<Int> {
    override fun hasMoreElements(): Boolean {
        return true
    }

    override fun nextElement(): Int {
        return 1
    }
}
