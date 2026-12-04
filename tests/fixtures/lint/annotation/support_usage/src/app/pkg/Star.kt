package app.pkg

import androidx.annotation.*
import java.lang.annotation.Target as JTarget

@IntRange(from = 10, to = 5) fun starRange(): Int = 1
@androidx.annotation.IntRange(from = 10, to = 5) fun qualifiedRange(): Int = 1
@JTarget(java.lang.annotation.ElementType.METHOD) annotation class Aliased
@Target(AnnotationTarget.FUNCTION) annotation class KotlinOnly
