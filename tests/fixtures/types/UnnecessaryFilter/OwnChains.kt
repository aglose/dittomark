package own.chains

fun pred(i: Int) = i > 1
class Mine { fun filter(p: (Int) -> Boolean): List<Int> = emptyList() }
class Wrap(val items: List<Int>) { fun filter(p: (Int) -> Boolean): List<Int> = items }

fun lam1(l: List<Int>) = l.filter({ it > 1 }).size
fun lam2(l: List<Int>) = l.filter(fun(x: Int): Boolean = x > 1).size
fun lam3(l: List<Int>) = l.filter(::pred).size
fun lam4(l: List<Int>, p: (Int) -> Boolean) = l.filter(p).size
fun lam5(l: List<Int>) = l.filter lbl@{ it > 1 }.size
fun lam6(l: List<Int>) = l.filter(({ it > 1 })).size
fun lam7(l: List<Int>) = l.filter(predicate = { it > 1 }).size
fun lam8(l: List<Int>) = l.filter {
    it > 1
}.size
fun lam9(l: List<Int>) = l.filter { x -> x > 1 }
    .count()
fun lam10(l: List<Int>) = l.filter { it > 1 } .isEmpty()
fun lam11(l: List<Int>) = l . filter{ it > 1 }
    . isNotEmpty ( )
fun lam12(l: List<Int>) = l.filter() { it > 1 }.size
fun lam13(l: List<Int>) = l.filter { it > 1 } .size

fun nxt1(l: List<Int>) = l.filter { it > 1 }?.size
fun nxt2(l: List<Int>?) = l?.filter { it > 1 }?.size
fun nxt3(l: List<Int>?) = l?.filter { it > 1 }?.count()
fun nxt4(l: List<Int>) = l.filter { it > 1 }.count()
fun nxt5(l: List<Int>) = l.filter { it > 1 }.count { it > 2 }
fun nxt6(l: List<Int>) = l.filter { it > 1 }.first()
fun nxt7(l: List<Int>) = l.filter { it > 1 }.first { it > 2 }
fun nxt8(l: List<Int>) = l.filter { it > 1 }.take(2).size
fun nxt9(l: List<Int>) = (l.filter { it > 1 }).size
fun nxt10(l: List<Int>) = l.filter { it > 1 }.also { }.size
fun nxt11(l: List<Int>) = l.filter { it > 1 }.lastOrNull()
fun nxt12(l: List<Int>) = l.filter { it > 1 }.single()
fun nxt13(l: List<Int>) = l.filter { it > 1 }.isNotEmpty()
fun nxt14(l: List<Int>) = l.filter { it > 1 }.isEmpty()
fun nxt15(l: List<Int>) = l.filter { it > 1 }.any()
fun nxt16(l: List<Int>) = l.filter { it > 1 }.none()
fun nxt17(l: List<Int>) = l.filter { it > 1 }.lastIndex
fun nxt18(l: List<Int>) = l.filter { it > 1 }.indices
fun nxt19(l: List<Int>) = l.filter { it > 1 }.count().toString()
fun nxt20(l: List<Int>) = l.filter { it > 1 }.size.toString()
fun nxt21(l: List<Int>) = l.filter { it > 1 }.filter { it > 2 }.size

fun rcv1(l: Set<Int>) = l.filter { it > 1 }.size
fun rcv2(l: Collection<Int>) = l.filter { it > 1 }.size
fun rcv3(l: Iterable<Int>) = l.filter { it > 1 }.count()
fun rcv4(l: Iterable<Int>) = l.filter { it > 1 }.isEmpty()
fun rcv5(l: Array<Int>) = l.filter { it > 1 }.size
fun rcv6(l: IntArray) = l.filter { it > 1 }.size
fun rcv7(l: Map<Int, Int>) = l.filter { it.key > 1 }.size
fun rcv8(l: Map<Int, Int>) = l.filter { it.key > 1 }.count()
fun rcv9(l: Map<Int, Int>) = l.filter { it.key > 1 }.isEmpty()
fun rcv10(l: Map<Int, Int>) = l.filter { it.key > 1 }.isNotEmpty()
fun rcv11(l: Sequence<Int>) = l.filter { it > 1 }.count()
fun rcv12(l: Sequence<Int>) = l.filter { it > 1 }.none()
fun rcv13(l: Sequence<Int>) = l.filter { it > 1 }.first()
fun rcv14(l: String) = l.filter { it > 'a' }.length
fun rcv15(l: String) = l.filter { it > 'a' }.isEmpty()
fun rcv16(l: String) = l.filter { it > 'a' }.isNotEmpty()
fun rcv17(l: CharSequence) = l.filter { it > 'a' }.count()
fun rcv18(l: MutableList<Int>) = l.filter { it > 1 }.size
fun rcv19(l: ArrayList<Int>) = l.filter { it > 1 }.size
fun rcv20(l: java.util.ArrayList<Int>) = l.filter { it > 1 }.size
fun rcv21(l: java.util.Set<Int>) = l.filter { it > 1 }.size
fun rcv22(l: List<Int>) = l.asSequence().filter { it > 1 }.count()
fun rcv23(l: List<Int>) = l.map { it + 1 }.filter { it > 1 }.size
fun rcv24(l: List<List<Int>>) = l.flatten().filter { it > 1 }.size
fun rcv25(l: ArrayDeque<Int>) = l.filter { it > 1 }.size
fun rcv26(l: List<Int>?) = l.orEmpty().filter { it > 1 }.size
fun rcv27(l: Wrap) = l.filter { it > 1 }.size
fun rcv28(l: Mine) = l.filter { it > 1 }.size
fun rcv29(l: Wrap) = l.items.filter { it > 1 }.size
fun rcv30(l: List<Int>) = l.toMutableList().filter { it > 1 }.size
fun rcv31() = listOf(1, 2).filter { it > 1 }.size
fun rcv32() = emptyList<Int>().filter { it > 1 }.size
fun rcv33() = mutableListOf(1).filter { it > 1 }.size
fun rcv34() = (1..5).filter { it > 1 }.size
fun rcv35() = "abc".toList().filter { it > 'a' }.size
fun rcv36() = "abc".asSequence().filter { it > 'a' }.count()
fun rcv37() = (1..5).filter { it > 1 }.count()

fun List<Int>.ext1() = filter { it > 1 }.size
fun List<Int>.ext2() = this.filter { it > 1 }.size
fun Sequence<Int>.ext3() = filter { it > 1 }.count()
fun List<Int>.ext4() = filter { it > 1 }.isEmpty()

@Suppress("UnnecessaryFilter")
fun sup1(l: List<Int>) = l.filter { it > 1 }.size

class Sup {
    @Suppress("UnnecessaryFilter")
    fun m(l: List<Int>) = l.filter { it > 1 }.size
    fun n(l: List<Int>) = l.filter { it > 1 }.size
}

fun local() {
    fun filter(p: (Int) -> Boolean): List<Int> = emptyList()
    val a = filter { it > 1 }.size
    val l = listOf(1)
    val b = l.filter { it > 1 }.size
}
