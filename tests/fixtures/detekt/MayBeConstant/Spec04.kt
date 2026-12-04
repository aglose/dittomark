object Something {
    const val A = 0
}

class Test {
    companion object {
        const val B = Something.A + 1
    }
}
