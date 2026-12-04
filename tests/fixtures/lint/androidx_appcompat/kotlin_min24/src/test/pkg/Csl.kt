package test.pkg

import android.content.res.Resources

fun csl(resources: Resources, theme: Resources.Theme) {
    resources.getColorStateList(1)
    resources.getColorStateList(2, theme)
    resources.getDrawable(3)
}
