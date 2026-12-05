package own.typealiases

import own.decl.Alias
import own.decl.Box
import own.decl.WithCompanion
import own.decl.WithCompanion.Companion.CONST
import own.decl.Obj.prop

fun typealiases() = listOf(Alias::class, Box::class, WithCompanion.CONST, own.decl.Other.prop)
