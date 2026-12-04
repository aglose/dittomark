package cases

/**
 * The outer class: [inner], [deepPrivate], [nestedOwn].
 */
class Outer {
    /**
     * The nested class: [nestedOwn] is registered with the outer class, not with this one.
     */
    class Nested {
        private val nestedOwn = 1

        inner class Deeper {
            private val deepPrivate = 2
        }
    }

    private val inner = 3
}
