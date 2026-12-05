package own07

import java.util.HashMap as JMap
import kotlin.collections.mutableListOf as mlo

fun importAliases() {
    var a = JMap<String, Int>()
    var b = mlo(1)
    // The alias hides the name it renames: unresolved here.
    var c = mutableListOf(1)
}
