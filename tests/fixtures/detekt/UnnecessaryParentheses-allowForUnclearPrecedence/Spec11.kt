class Clazz(
    private val func: (X, Y) -> Z
) {
    constructor() : this({ first, second -> true })
}
