// Own cases: operators and conventions the compiler resolves to calls (or not).
package own001

import androidx.compose.runtime.*

fun update(value: Any?) = Unit

class Box(var count: Int, val items: MutableList<Int>, val map: MutableMap<String, Int>)

@Composable
fun Example(flag: Boolean, a: Int, b: Int, text: String?, box: Box, list: List<Int>, arr: IntArray) {
    LaunchedEffect("eq") { update(a == b) }
    LaunchedEffect("neq") { update(a != b) }
    LaunchedEffect("lt") { update(a < b) }
    LaunchedEffect("plus") { update(a + b) }
    LaunchedEffect("not") { update(!flag) }
    LaunchedEffect("minus") { update(-a) }
    LaunchedEffect("bang") { update(text!!) }
    LaunchedEffect("elvis") { update(text ?: "") }
    LaunchedEffect("safe") { update(text?.length) }
    LaunchedEffect("in") { update(a in list) }
    LaunchedEffect("range") { update(a..b) }
    LaunchedEffect("to") { update(a to b) }
    LaunchedEffect("get") { update(list[0]) }
    LaunchedEffect("mapget") { update(box.map["k"]) }
    LaunchedEffect("set") { box.map["k"] = 1 }
    LaunchedEffect("arrset") { arr[0] = 1 }
    LaunchedEffect("arrinc") { arr[0] += 1 }
    LaunchedEffect("inc") { box.count++ }
    LaunchedEffect("preinc") { ++box.count }
    LaunchedEffect("pluseq") { box.count += 1 }
    LaunchedEffect("listpluseq") { box.items += 1 }
    LaunchedEffect("assign") { box.count = 1 }
    LaunchedEffect("is") { update(text is String) }
    LaunchedEffect("as") { update(text as Any) }
    LaunchedEffect("template") { update("$a ${b + 1}") }
    LaunchedEffect("for") { for (i in list) update(i) }
    LaunchedEffect("forrange") { for (i in 0 until a) update(i) }
    LaunchedEffect("destructure") {
        val (x, y) = a to b
        update(x + y)
    }
    LaunchedEffect("refeq") { update(box === box) }
    LaunchedEffect("and") { update(flag && a > 0) }
}
