class Thing {
    var someProperty: Int
        /**
         * Do not use this getter
         *
         * @deprecated Do not use it
         */
        get() = 10
        set(value) { println(value) }
}
