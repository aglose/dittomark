package com.intellij.psi.util
import com.intellij.psi.PsiElement
object PsiTreeUtil {
    fun <T : PsiElement> getParentOfType(element: PsiElement?, aClass: Class<T>): T? = null
}
