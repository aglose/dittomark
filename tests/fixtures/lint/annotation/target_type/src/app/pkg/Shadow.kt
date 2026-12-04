package app.pkg

import androidx.annotation.ColorInt


@ColorInt fun shadowed1(): Local = Local()
@ColorInt fun shadowed2(): Int = 1
class Gen<X> @ColorInt constructor()
class Outer { class Inner @ColorInt constructor() }
class Local
object Obj
@ColorInt fun obj(): Obj? = Obj
@ColorInt fun inArray(): Array<Local> = arrayOf()
