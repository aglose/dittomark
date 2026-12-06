package com.intellij.psi
interface PsiElement {
    fun getParent(): PsiElement?
}
interface PsiMember : PsiElement {
    fun getContainingClass(): PsiClass?
}
interface PsiClass : PsiMember
interface PsiMethod : PsiMember {
    fun getBody(): PsiElement?
}
interface PsiVariable : PsiElement {
    fun getInitializer(): PsiElement?
}
interface PsiField : PsiVariable, PsiMember
