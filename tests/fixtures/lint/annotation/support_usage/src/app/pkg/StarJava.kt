package app.pkg

import java.lang.annotation.*

@Target(ElementType.METHOD) annotation class StarJava
@kotlin.annotation.Target(AnnotationTarget.FUNCTION) @Target(ElementType.METHOD) annotation class StarJava2
