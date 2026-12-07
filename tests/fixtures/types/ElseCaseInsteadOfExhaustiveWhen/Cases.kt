package elsewhen

enum class Color { RED, GREEN, BLUE }
sealed class Res {
    class Ok : Res()
    data object Err : Res()
}
sealed interface State {
    data object Idle : State
}
typealias ColorAlias = Color

fun cases(
    c: Color,
    nc: Color?,
    b: Boolean,
    nb: Boolean?,
    r: Res,
    s: State,
    ca: ColorAlias,
    ce: CrossEnum,
    cs: CrossSealed,
    a: Any,
    i: Int,
) {
    when (c) { Color.RED -> 1; else -> 2 }
    when (nc) { Color.RED -> 1; else -> 2 }
    when (b) { true -> 1; else -> 2 }
    when (nb) { true -> 1; else -> 2 }
    when (r) { is Res.Ok -> 1; else -> 2 }
    when (s) { is State.Idle -> 1; else -> 2 }
    when (ca) { Color.RED -> 1; else -> 2 }
    when (ce) { CrossEnum.A -> 1; else -> 2 }
    when (cs) { is CrossSealed.One -> 1; else -> 2 }
    when (val x = c) { Color.RED -> 1; else -> 2 }
    if (a is Color) {
        when (a) { Color.RED -> 1; else -> 2 }
    }
    when (c) {
        Color.RED -> 1
        Color.GREEN -> 2
        Color.BLUE -> 3
    }
    when {
        b -> 1
        else -> 2
    }
    when (i) {
        1 -> 1
        else -> 2
    }
}
