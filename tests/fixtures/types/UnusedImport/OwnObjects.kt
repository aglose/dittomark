package own.objects

import own.decl.Child
import own.decl.Child.inherited
import own.decl.Color
import own.decl.Color.GREEN
import own.decl.Color.RED
import own.decl.Obj
import own.decl.Obj.foo
import own.decl.Obj.prop
import own.decl.Other
import own.decl.Outer.Nested
import own.decl.Outer.NestedObj
import own.decl.WithCompanion
import own.decl.WithCompanion.Companion.create
import own.decl.WithNamedCompanion
import own.decl.WithNamedCompanion.Factory.make

fun objs() = listOf(Other.foo(), Obj.prop, inherited(), create(), make(), RED, Color.GREEN, Nested(), NestedObj, Child, WithNamedCompanion, WithCompanion)
