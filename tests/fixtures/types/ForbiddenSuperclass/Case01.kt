package case01

open class ForbiddenBase
interface ForbiddenIface

open class Mid : ForbiddenBase()
class TransitiveChild : Mid()

class DirectChild : ForbiddenBase()
class IfaceImpl : ForbiddenIface
interface SubIface : ForbiddenIface

object ObjChild : ForbiddenBase()

class WithCompanion {
    companion object : ForbiddenBase()
}

fun makeAnon(): ForbiddenBase = object : ForbiddenBase() {}

@Suppress("ForbiddenSuperclass")
class Suppressed : ForbiddenBase()
