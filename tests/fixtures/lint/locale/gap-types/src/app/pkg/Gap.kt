package app.pkg

const val FMT = "%d"

object Holder {
    const val INNER = "%f"
}

fun gaps(s: String) {
    // The format through a constant or a variable (lint's ConstantEvaluator follows them).
    String.format(FMT, 1)
    String.format(Holder.INNER, 1)
    val local = "%d"
    String.format(local, 1)
    // A receiver whose type is inferred.
    "o".let { it.toUpperCase() }
    "p".run { toUpperCase() }
    s.toUpperCase()
    "q".trim().toLowerCase()
}
