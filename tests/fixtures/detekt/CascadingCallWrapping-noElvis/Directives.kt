// The name of a package or import directive is a chain of qualified expressions too.
package fixtures
    .cascading.call
    .wrapping.directives

import kotlin
    .collections.List
import kotlin
    .collections.Map as M
import kotlin
    .collections
    .Set
import kotlin.collections
    .MutableList
import kotlin
    .collections.*
import kotlin
    .io.path.*
import kotlin /* one
    two */ .text.Regex
import kotlin
    .text /* one
    two */ .StringBuilder
import kotlin.collections.Collection
import kotlin
    .`annotation`.`Target`

// Types and annotations are not expressions.
@kotlin
    .Suppress("unused")
val x: kotlin
    .collections.List<Int> = kotlin
    .collections.emptyList()
