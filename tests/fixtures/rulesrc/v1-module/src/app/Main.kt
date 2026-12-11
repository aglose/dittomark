package app

import kotlinx.coroutines.GlobalScope

var counter = 0
val fixed = 1

class WorkerImpl {
    fun fooBar() = GlobalScope.toString()

    fun plain() = 1
}

@Suppress("OldClassNames")
class SilencedImpl

@Suppress("DeprecatedAlias")
class SilencedByIdImpl

class Other {
    fun FOOTER() = 2
}
