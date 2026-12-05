package own.abstracts

abstract class Other1 : I1 { override fun a() {}; fun x() {} }
abstract class Other2 : OtherI { fun x() {} }
abstract class Other3 : OtherD { fun x() {} }
abstract class Other4 : OtherBase() { fun x() {} }
abstract class Other5 : OtherAbs() { fun x() {} }
abstract class Other6 : OtherAbs() { override fun ab() {}; fun x() {} }

interface OtherI { fun o() }
interface OtherD { fun d() {} }
open class OtherBase { fun b() {} }
abstract class OtherAbs { abstract fun ab() }
