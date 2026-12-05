package c8

val listA = listOf(1)
val listB = listOf(1)
val mutableList = mutableListOf(1)
val b = listOf(2) === listA || listA === listB || mutableList === mutableListOf(2)
