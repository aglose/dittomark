#!/usr/bin/env kotlin
@file:Suppress("unused")

import kotlin.collections.List

// comment
val a = 1
  val b = 2

println(a)
    println(b)

fun f() {
    println()
  println()
}

if (a == 1) {
    println()
      } else {
  println()
}

listOf(1)
    .map { it }
  .forEach {
        println(it)
    }

class C(
    val a: Int,
  val b: Int,
) {
  fun f() = 1
}

val s = """
    text
        """.trimIndent()

plugins {
    id("x")
      id("y")
}

dependencies {
    implementation(
        "a",
      )
}

foo {
    bar {
  baz()
    }
}
    // trailing
