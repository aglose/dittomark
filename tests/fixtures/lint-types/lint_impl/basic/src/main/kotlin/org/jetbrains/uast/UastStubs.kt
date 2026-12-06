package org.jetbrains.uast
interface UElement
interface UMultiResolvable
interface UExpression : UElement
interface UCallExpression : UExpression, UMultiResolvable
