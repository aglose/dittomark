// Cases from detekt's CascadingCallWrappingSpec, one property per snippet.

val a0 = 0
    .plus(0).plus(0).plus(0)

val a1 = 0.plus(0).plus(0)

val a2 = 0
    .plus(0)
    .plus(0)

val a3 = 0.plus(0).plus(0)
    .plus(0)
    .plus(0)

val a4 = 0
    ?.plus(0)?.plus(0)

val a5 = 0!!
    .plus(0)!!.plus(0)

val a6 = ""
    .plus("").length

val b6 = ""
    .length.plus(0)

val a7 = 0
    .plus(
        0
    )
    .let {
        0
    }

val a8 = 0
    .plus(
        0
    )
    .let {
        0
    }.plus(
        0
    )

val a9 = 0.plus(
    0
).let {
    0
}

val a10 = 0.plus(
    0
)

val a11 = 0
    .plus(0)
    ?: 0

val a12 = 0
    .plus(0) ?: 42

val a13 = 0
    .plus(0) ?: run {
  42
}
