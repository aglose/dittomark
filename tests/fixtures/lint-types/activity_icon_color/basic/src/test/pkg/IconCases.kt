package test.pkg

import android.annotation.SuppressLint
import androidx.wear.ongoing.OngoingActivity

class OtherBuilder {
    fun setStaticIcon(icon: Int) {}
}

class IconCases {
    fun test(builder: OngoingActivity.Builder, other: OtherBuilder) {
        builder.setAnimatedIcon(R.drawable.ic_red_vec)
        builder.setStaticIcon(R.drawable.ic_white_vec)
        builder.setStaticIcon(R.drawable.ic_black_vec)
        builder.setStaticIcon(R.drawable.ic_8hex_vec)
        builder.setStaticIcon(R.drawable.ic_red_png)
        builder.setAnimatedIcon(R.drawable.ic_white_png)
        builder.setAnimatedIcon(R.drawable.ic_aa_png)
        builder.setStaticIcon(R.drawable.ic_grey_solid_png)
        builder.setStaticIcon(R.mipmap.ic_mip_red)
        val localIcon = R.drawable.ic_local_red
        builder.setAnimatedIcon(localIcon)
        other.setStaticIcon(R.drawable.ic_unused_red_vec)
    }

    @SuppressLint("ActivityIconColor")
    fun suppressed(builder: OngoingActivity.Builder) {
        builder.setStaticIcon(R.drawable.ic_suppressed_png)
    }
}
