class Thing {
    var someProperty: Int
        get() = 10
        /**
         * Do not use this setter
         *
         * @deprecated Do not use it
         */
        set(value) { println(value) }
}
