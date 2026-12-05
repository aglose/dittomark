package own.alias

import kotlin.collections.emptyList as listOf2
import kotlin.collections.listOf as makeList
import kotlin.collections.setOf as mySet

// an alias is another name: the callee text is not listOf
val aliased = makeList<Int>()
val aliasedSet = mySet<Int>()
val aliasedEmpty: List<Int> = listOf2()


// the original names are hidden by the alias
val hidden = listOf<Int>()
val stillThere = mapOf<Int, Int>()
val emptyHidden = emptyList<Int>()
