package test.pkg

import com.google.errorprone.annotations.CompileTimeConstant as Ctc

object Names {
    const val CONST = "c"
    val plain = "p"
    @JvmField val field = "f"
    var mutable = "m"
    private val hidden = "h"
    fun get(@Ctc key: String) = key
    fun useHidden() = get(hidden)
}

class Other(private val logger: Logger, private val names: Names) {
    fun use(x: String, @Ctc y: String) {
        logger.log(x)
        logger.log(y)
        logger.log(Names.CONST)
        logger.log(Names.plain)
        logger.log(Names.field)
        logger.log(Names.mutable)
        logger.log(names.plain)
        Names.get(x)
        Names.get(y + "a")
        Names.get(y + x)
        Names.get(if (x.isEmpty()) y else "z")
        Names.get(if (x.isEmpty()) y else x)
        val l = listOf("a")
        Names.get(l[0])
    }
}

class CtorFieldVar(@field:Ctc var fieldVar: String, @Ctc private var privVar: String)
