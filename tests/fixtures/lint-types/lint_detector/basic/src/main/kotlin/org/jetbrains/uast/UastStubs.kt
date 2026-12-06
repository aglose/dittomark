package org.jetbrains.uast
import com.intellij.psi.*
interface UElement
interface UClass : UElement, PsiClass
interface UMethod : UElement, PsiMethod
interface UField : UElement, PsiField
