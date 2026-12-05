package c74

import t36.x.y.z.AnnotationA
import t36.x.y.z.AnnotationB

class SomeClass {
    @AnnotationB(attribute = AnnotationA())
    val someProp: Int = 42
}
