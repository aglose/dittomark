package com.example

import javax.inject.Inject

class Repository @Inject constructor(private val api: Any) {
    init {
        println("warming up")
    }
}

class Cache {
    @Inject
    constructor(size: Int)

    init {
        println("secondary")
    }
}

class Plain(private val api: Any) {
    init {
        println("fine: not injected")
    }
}

class OtherInject @com.example.ds.Inject constructor() {
    init {
        println("fine: another Inject")
    }
}

class FieldInjected {
    @Inject
    lateinit var api: Any

    init {
        println("fine: the constructor is not injected")
    }
}

@Suppress("NoInitBlockWithInject")
class Suppressed @Inject constructor() {
    init {
        println("suppressed")
    }
}

object Holder {
    init {
        println("fine: an object")
    }
}
