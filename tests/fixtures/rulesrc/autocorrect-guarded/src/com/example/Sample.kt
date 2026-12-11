package com.example

class Inventory(private val items: List<String>) {
    fun distinctItems(): Set<String> = items.toList().toSet()

    fun none(): List<String> = listOf()

    fun some(): List<String> = listOf("a", "b")

    fun keys(map: Map<String, Int>): Set<String> {
        val all = map.keys
            .toList()
            .toSet()
        return all + listOf<String>().toSet()
    }

    fun plain(): Set<String> = items.toSet()
}
