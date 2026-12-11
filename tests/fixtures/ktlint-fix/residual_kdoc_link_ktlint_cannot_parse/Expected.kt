package p

class KdocLink(root: String) {
    /** English text of `R.string.[pkg.]name`, or null when unresolvable. */
    fun resolveString(pkg: String?, name: String): String? = if (pkg == null) name else null


    fun other(a: Int,b: Int) = a+b
}
