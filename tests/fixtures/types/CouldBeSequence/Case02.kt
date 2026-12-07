package c2
val x = "a,b,c".split(",").map { it.trim() }.filter { it.isNotEmpty() }.map { it.length }
