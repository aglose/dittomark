package own04

import kotlin.properties.Delegates

class D {
    var declared: MutableList<Int> by Delegates.notNull()
    var observed by Delegates.observable(mutableListOf(1)) { _, _, _ -> }
    var map = mutableMapOf<String, Any?>()
    var fromMap: MutableList<Int> by map
}
