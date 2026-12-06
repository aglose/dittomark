package com.android.tools.lint.detector.api
import org.jetbrains.uast.UElement
open class Detector {
    open fun visitAnnotationUsage(context: Any, element: UElement, annotationInfo: Any, usageInfo: Any) {}
    open fun visitAnnotationUsage(context: Any, element: UElement) {}
}
