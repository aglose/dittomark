package test.pkg

import androidx.annotation.Size

fun exactStr(@Size(3) s: String) {}
fun minStr(@Size(min = 2) s: String) {}
fun maxStr(@Size(max = 4) s: String) {}
fun rangeStr(@Size(min = 2, max = 4) s: String) {}
fun multStr(@Size(multiple = 2) s: String) {}
fun exactArr(@Size(2) a: IntArray) {}
fun minArr(@Size(min = 2) a: IntArray) {}
fun maxArr(@Size(max = 3) a: IntArray) {}
fun multArr(@Size(multiple = 2) a: IntArray) {}
fun minMultArr(@Size(min = 4, multiple = 2) a: IntArray) {}
fun exactList(@Size(2) l: List<Int>) {}

fun testSize(unknown: String, unknownArr: IntArray) {
    exactStr("ab")
    exactStr("abc")
    exactStr("abcd")
    exactStr("")

    minStr("a")
    minStr("ab")

    maxStr("abcde")
    maxStr("abcd")

    rangeStr("a")
    rangeStr("ab")
    rangeStr("abcd")
    rangeStr("abcde")

    multStr("abc")
    multStr("abcd")

    exactArr(intArrayOf(1))
    exactArr(intArrayOf(1, 2))
    exactArr(intArrayOf(1, 2, 3))
    exactArr(IntArray(1))
    exactArr(IntArray(2))

    minArr(intArrayOf(1))
    minArr(intArrayOf(1, 2))

    maxArr(intArrayOf(1, 2, 3, 4))
    maxArr(intArrayOf(1, 2, 3))

    multArr(intArrayOf(1, 2, 3))
    multArr(intArrayOf(1, 2))

    minMultArr(intArrayOf(2, 4))
    minMultArr(intArrayOf(1, 2, 3, 4, 5))
    minMultArr(intArrayOf(1, 2, 3, 4))

    exactList(listOf(1))
    exactList(listOf(1, 2))
    exactList(emptyList())

    exactStr(unknown)
    exactArr(unknownArr)
}
