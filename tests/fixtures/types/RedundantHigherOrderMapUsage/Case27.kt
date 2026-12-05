package c27

fun List<String>.map(f: (String) -> String) = this

fun f(l: List<String>, k: List<Int>) {
    l.map { it }
    k.map { it }
}
