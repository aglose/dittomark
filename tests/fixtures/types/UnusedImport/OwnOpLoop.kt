package own.oploop

import own.decl.Box
import own.decl.hasNext
import own.decl.iterator
import own.decl.next

fun loop(a: Box) {
    for (x in a) {
        println(x)
    }
}
