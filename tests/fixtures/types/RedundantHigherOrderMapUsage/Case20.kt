package c20

fun f(l: List<Int>?, a: ArrayList<Int>, j: java.util.LinkedList<Int>, h: java.util.HashSet<Int>, st: java.util.Stack<Int>) {
    l?.map { it }
    l.orEmpty().map { it }
    a.map { it }
    j.map { it }
    h.map { it }
    st.map { it }
    l!!.map { it }
}
