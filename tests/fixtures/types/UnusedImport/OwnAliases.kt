package own.aliases

import own.decl.Box as B
import own.decl.Documented as DocAlias
import own.decl.Obj as O
import own.decl.shadowed as shadowed2
import own.decl.topFun as aliasedFun
import own.decl.topFun2
import own.decl.topFun2 as tf2
import own.decl.topVal as unusedAlias

/** See [DocAlias]. */
fun aliases(x: B) = aliasedFun() + O.foo() + tf2(1) + x.v
