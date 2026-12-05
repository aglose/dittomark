package c60

interface Detektion
class DelegatingResult(
    result: Detektion,
    val findings: Map<Any,Any>
) : Detektion by result
