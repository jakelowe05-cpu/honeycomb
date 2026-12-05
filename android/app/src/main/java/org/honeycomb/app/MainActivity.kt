package org.honeycomb.app

import android.app.Activity
import android.content.Intent
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.net.Uri
import android.os.Bundle
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.Button
import android.widget.GridLayout
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView

class MainActivity : Activity() {
    private val prefs by lazy { getSharedPreferences("honeycomb", MODE_PRIVATE) }
    private lateinit var content: LinearLayout
    private lateinit var status: TextView
    private var selectedFolder: Uri? = null

    private val ink = 0xFF26372D.toInt()
    private val muted = 0xFF647166.toInt()
    private val paper = 0xFFF5F3EC.toInt()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        selectedFolder = prefs.getString("backup_folder", null)?.let(Uri::parse)
        showHome()
    }

    private fun rounded(color: Int, radius: Float = 28f): GradientDrawable =
        GradientDrawable().apply {
            setColor(color)
            cornerRadius = radius * resources.displayMetrics.density
        }

    private fun base(title: String, subtitle: String) {
        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(22, 24, 22, 18)
            setBackgroundColor(paper)
        }
        root.addView(TextView(this).apply {
            text = "h o n e y c o m b"
            textSize = 14f
            setTextColor(0xFF58745D.toInt())
            typeface = Typeface.DEFAULT_BOLD
        })
        root.addView(TextView(this).apply {
            text = title
            textSize = 28f
            setTextColor(ink)
            typeface = Typeface.DEFAULT_BOLD
            setPadding(0, 16, 0, 3)
        })
        root.addView(TextView(this).apply {
            text = subtitle
            textSize = 14f
            setTextColor(muted)
        })
        val scroll = ScrollView(this)
        content = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(0, 18, 0, 12)
        }
        scroll.addView(content)
        root.addView(scroll, LinearLayout.LayoutParams(-1, 0, 1f))
        setContentView(root)
    }

    private fun addText(text: String, size: Float = 15f, bold: Boolean = false) {
        content.addView(TextView(this).apply {
            this.text = text
            textSize = size
            setTextColor(ink)
            if (bold) typeface = Typeface.DEFAULT_BOLD
            setPadding(0, 9, 0, 9)
        })
    }

    private fun addButton(label: String, action: () -> Unit) {
        content.addView(Button(this).apply {
            text = label
            isAllCaps = false
            setOnClickListener { action() }
        }, LinearLayout.LayoutParams(-1, -2).apply { bottomMargin = 8 })
    }

    private fun addTile(
        grid: GridLayout,
        emoji: String,
        name: String,
        description: String,
        color: Int,
        action: () -> Unit
    ) {
        val card = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.START
            setPadding(17, 17, 15, 17)
            background = rounded(color, 22f)
            isClickable = true
            isFocusable = true
            setOnClickListener { action() }
        }
        card.addView(TextView(this).apply {
            text = emoji
            textSize = 27f
            setPadding(0, 0, 0, 13)
        })
        card.addView(TextView(this).apply {
            text = name
            textSize = 17f
            setTextColor(ink)
            typeface = Typeface.DEFAULT_BOLD
        })
        card.addView(TextView(this).apply {
            text = description
            textSize = 12f
            setTextColor(0xFF46564A.toInt())
            setPadding(0, 5, 0, 0)
        })
        val params = GridLayout.LayoutParams().apply {
            width = 0
            height = ViewGroup.LayoutParams.WRAP_CONTENT
            columnSpec = GridLayout.spec(GridLayout.UNDEFINED, 1f)
            setMargins(0, 0, 10, 12)
        }
        grid.addView(card, params)
    }

    private fun showHome() {
        base("Welcome to your world.", "Your people. Your memories. Your digital home.")
        val intro = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(18, 18, 18, 18)
            background = rounded(0xFFE4EBDD.toInt(), 24f)
        }
        intro.addView(TextView(this).apply {
            text = "A space that's yours"
            textSize = 19f
            setTextColor(ink)
            typeface = Typeface.DEFAULT_BOLD
        })
        intro.addView(TextView(this).apply {
            text = "Bring your files, devices, and trusted people together in one place."
            textSize = 13f
            setTextColor(muted)
            setPadding(0, 6, 0, 12)
        })
        intro.addView(Button(this).apply {
            text = if (selectedFolder == null) "Set up my first backup" else "View my backup settings"
            isAllCaps = false
            setOnClickListener { showBackup() }
        })
        content.addView(intro, LinearLayout.LayoutParams(-1, -2).apply { bottomMargin = 18 })

        addText("EXPLORE YOUR HONEYCOMB", 11f, true)
        val grid = GridLayout(this).apply {
            columnCount = 2
            useDefaultMargins = false
        }
        addTile(grid, "🏡", "My Space", "Everything that's yours.", 0xFFE9C98D.toInt()) { showBackup() }
        addTile(grid, "💛", "My People", "Friends, family, community.", 0xFFECC8B9.toInt()) {
            showInfo("My People", "Your personal community space will live here. Friend invitations, accounts, posts, groups, and messaging are not implemented in this Android preview yet.")
        }
        addTile(grid, "📁", "My Files", "Your digital belongings.", 0xFFC9D9E8.toInt()) {
            showInfo("My Files", "A unified Honeycomb file browser is planned. This preview does not yet manage or sync your files.")
        }
        addTile(grid, "🛡️", "My Protection", "Keep what matters safe.", 0xFFD5E2B9.toInt()) { showBackup() }
        addTile(grid, "🎬", "My Media", "Music, movies, and memories.", 0xFFDCCCE8.toInt()) {
            showInfo("My Media", "A local media library and player are planned. No media is uploaded or shared by this preview.")
        }
        addTile(grid, "✨", "My World", "Tools and possibilities.", 0xFFE9DDBB.toInt()) {
            showInfo("My World", "Applications, integrations, privacy controls, and preferences are planned.")
        }
        content.addView(grid)
        addText("Your digital life, connected your way.", 12f)
        addText("ANDROID PREVIEW • Folder selection is available; backup encryption, friend pairing, and peer replication are not yet implemented here.", 11f)
    }

    private fun showBackup() {
        base("My Protection", "Choose a folder you want Honeycomb to protect.")
        status = TextView(this).apply {
            textSize = 14f
            setTextColor(0xFF334638.toInt())
            setPadding(0, 12, 0, 12)
        }
        content.addView(status)
        addButton("Choose folder on this device") {
            val intent = Intent(Intent.ACTION_OPEN_DOCUMENT_TREE)
            intent.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION or Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION)
            startActivityForResult(intent, 4102)
        }
        addButton("Forget selected folder") {
            selectedFolder = null
            prefs.edit().remove("backup_folder").apply()
            updateFolderStatus()
        }
        addText("Important: selecting a folder does not create a backup yet. Encryption, scheduled backup, peer replication, and restore are not implemented in this Android build.", 13f)
        addButton("Back to my home") { showHome() }
        updateFolderStatus()
    }

    private fun updateFolderStatus() {
        if (!::status.isInitialized) return
        status.text = selectedFolder?.let { "Selected folder:\n$it\n\nFolder access permission is saved on this device." }
            ?: "No folder selected yet."
    }

    @Deprecated("Deprecated in Android API; retained for broad device compatibility")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        if (requestCode == 4102 && resultCode == Activity.RESULT_OK) {
            val uri = data?.data ?: return
            val flags = data.flags and (Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION)
            contentResolver.takePersistableUriPermission(uri, flags)
            selectedFolder = uri
            prefs.edit().putString("backup_folder", uri.toString()).apply()
            updateFolderStatus()
        }
    }

    private fun showInfo(title: String, message: String) {
        base(title, "A part of your Honeycomb")
        addText(message)
        addButton("Back to my home") { showHome() }
    }
}
