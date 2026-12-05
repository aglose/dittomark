package c57

import java.util.HashMap
import kotlin.reflect.KClass

annotation class Ann(val value: KClass<*>)

@Ann(HashMap::class)
fun foo() {}
