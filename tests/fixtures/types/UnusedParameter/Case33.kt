package c33

private class ClassWithSecondaryConstructor {
    constructor(used: Any, unused: Any) {
        used.toString()
    }

    constructor(used: Any)
}
