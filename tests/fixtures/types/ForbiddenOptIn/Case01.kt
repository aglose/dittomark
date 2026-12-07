package case01

@RequiresOptIn
annotation class MyExperimental

@RequiresOptIn
annotation class NoReasonApi

@RequiresOptIn
annotation class AllowedApi

@RequiresOptIn
annotation class QualifiedMarker

annotation class OptIn(vararg val markerClass: kotlin.reflect.KClass<*>)

@kotlin.OptIn(MyExperimental::class)
fun f1() {}

@kotlin.OptIn(MyExperimental::class, NoReasonApi::class)
fun f2() {}

@kotlin.OptIn(AllowedApi::class)
fun ok1() {}

@kotlin.OptIn(case01.QualifiedMarker::class)
fun f3() {}

@OptIn(MyExperimental::class)
fun shadowedOptInOk() {}

@Suppress("ForbiddenOptIn")
@kotlin.OptIn(MyExperimental::class)
fun suppressed() {}
