package com.logosforgestudios.diamond

import android.app.Activity
import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.ColorMatrix
import android.graphics.ColorMatrixColorFilter
import android.graphics.Paint
import android.graphics.Rect
import android.graphics.Typeface
import android.graphics.drawable.BitmapDrawable
import android.graphics.drawable.GradientDrawable
import android.os.Build
import android.os.Bundle
import android.view.Choreographer
import android.view.Gravity
import android.view.KeyEvent
import android.view.MotionEvent
import android.view.SurfaceHolder
import android.view.SurfaceView
import android.view.View
import android.view.ViewGroup
import android.view.WindowInsets
import android.view.WindowInsetsController
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import com.logosforgestudios.diamond.engine.Mc264NativeBridge
import java.io.File
import java.util.zip.ZipFile
import kotlin.math.abs
import kotlin.math.hypot

class Mc264GameActivity : Activity(), SurfaceHolder.Callback, Choreographer.FrameCallback {
    private lateinit var surfaceView: SurfaceView
    private lateinit var hudView: TextView
    private lateinit var inGameOverlay: FrameLayout
    private lateinit var titleOverlay: FrameLayout
    private lateinit var worldSelectOverlay: FrameLayout
    private lateinit var pauseOverlay: FrameLayout
    private lateinit var worldListContainer: LinearLayout
    private lateinit var hotbarSlots: MutableList<FrameLayout>
    private lateinit var selectedLabelView: TextView

    private var jarPath: String = ""
    private var instanceDir: String = ""
    private var currentWorldName: String = "Deep Freeze World"
    private var inWorld: Boolean = false
    private var paused: Boolean = false
    private var showF3: Boolean = false
    private var running: Boolean = false
    private var frameCounter: Long = 0L
    private var surfaceAttached: Boolean = false
    private var selectedSlotIndex: Int = 3

    private var moveStrafe: Float = 0f
    private var moveForward: Float = 0f
    private var jumpHeld: Boolean = false
    private var sneakHeld: Boolean = false

    private var lookPointerId: Int = MotionEvent.INVALID_POINTER_ID
    private var lastLookX: Float = 0f
    private var lastLookY: Float = 0f

    private data class HotbarItem(
        val blockId: Int,
        val displayName: String,
        val textureEntry: String,
        val fallbackEntry: String?,
        val tintRgb: Int?,
        val fallbackColor: Int,
    )

    private val hotbarItems = listOf(
        HotbarItem(5, "Grass Block", "assets/minecraft/textures/block/grass_block_top.png", null, 0x79C05A, 0xFF67A846.toInt()),
        HotbarItem(4, "Dirt", "assets/minecraft/textures/block/dirt.png", null, null, 0xFF866043.toInt()),
        HotbarItem(3, "Stone", "assets/minecraft/textures/block/stone.png", null, null, 0xFF7D7D81.toInt()),
        HotbarItem(13, "Cobblestone", "assets/minecraft/textures/block/cobblestone.png", null, null, 0xFF7A7A7A.toInt()),
        HotbarItem(14, "Oak Planks", "assets/minecraft/textures/block/oak_planks.png", null, null, 0xFFA2824E.toInt()),
        HotbarItem(10, "Oak Log", "assets/minecraft/textures/block/oak_log.png", null, null, 0xFF6D5532.toInt()),
        HotbarItem(7, "Packed Ice", "assets/minecraft/textures/block/packed_ice.png", null, null, 0xFF8DB4FA.toInt()),
        HotbarItem(8, "Brittle Ice", "assets/minecraft/textures/block/blue_ice.png", "assets/minecraft/textures/block/ice.png", null, 0xFF74A7FD.toInt()),
        HotbarItem(9, "Snow Block", "assets/minecraft/textures/block/snow.png", null, null, 0xFFF4F8FC.toInt()),
    )

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        jarPath = intent?.getStringExtra(EXTRA_JAR_PATH).orEmpty()
        instanceDir = intent?.getStringExtra(EXTRA_INSTANCE_DIR).orEmpty()
        if (jarPath.isNotEmpty() || instanceDir.isNotEmpty()) {
            Mc264NativeBridge.initSession(jarPath, instanceDir)
        }
        Mc264NativeBridge.setSelectedBlock(hotbarItems[selectedSlotIndex].blockId)

        val density = resources.displayMetrics.density
        val dp = { v: Int -> (v * density).toInt() }

        val root = FrameLayout(this).apply {
            setBackgroundColor(Color.BLACK)
        }

        surfaceView = SurfaceView(this).apply {
            holder.addCallback(this@Mc264GameActivity)
            setOnTouchListener { _, event -> handleLookTouch(event) }
        }
        root.addView(
            surfaceView,
            FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.MATCH_PARENT,
            ),
        )

        inGameOverlay = buildInGameHud(dp)
        inGameOverlay.visibility = View.GONE
        root.addView(
            inGameOverlay,
            FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.MATCH_PARENT,
            ),
        )

        titleOverlay = buildTitleOverlay(dp)
        root.addView(
            titleOverlay,
            FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.MATCH_PARENT,
            ),
        )

        worldSelectOverlay = buildWorldSelectOverlay(dp)
        worldSelectOverlay.visibility = View.GONE
        root.addView(
            worldSelectOverlay,
            FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.MATCH_PARENT,
            ),
        )

        pauseOverlay = buildPauseOverlay(dp)
        pauseOverlay.visibility = View.GONE
        root.addView(
            pauseOverlay,
            FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.MATCH_PARENT,
            ),
        )

        setContentView(root)
        enableImmersiveMode()
    }

    private fun decodeJarBitmap(entryPath: String, tintRgb: Int? = null): Bitmap? {
        if (jarPath.isEmpty()) return null
        val file = File(jarPath)
        if (!file.isFile) return null
        return runCatching {
            ZipFile(file).use { zip ->
                val entry = zip.getEntry(entryPath) ?: return@use null
                zip.getInputStream(entry).use { stream ->
                    val raw = BitmapFactory.decodeStream(stream) ?: return@use null
                    val square = if (raw.height > raw.width && raw.width > 0) {
                        Bitmap.createBitmap(raw, 0, 0, raw.width, raw.width)
                    } else {
                        raw
                    }
                    if (tintRgb == null) {
                        square
                    } else {
                        val out = Bitmap.createBitmap(square.width, square.height, Bitmap.Config.ARGB_8888)
                        val canvas = Canvas(out)
                        val r = ((tintRgb shr 16) and 0xFF) / 255f
                        val g = ((tintRgb shr 8) and 0xFF) / 255f
                        val b = (tintRgb and 0xFF) / 255f
                        val cm = ColorMatrix(
                            floatArrayOf(
                                r, 0f, 0f, 0f, 0f,
                                0f, g, 0f, 0f, 0f,
                                0f, 0f, b, 0f, 0f,
                                0f, 0f, 0f, 1f, 0f,
                            ),
                        )
                        val paint = Paint().apply {
                            colorFilter = ColorMatrixColorFilter(cm)
                            isFilterBitmap = false
                        }
                        canvas.drawBitmap(square, 0f, 0f, paint)
                        out
                    }
                }
            }
        }.getOrNull()
    }

    private fun buildTitleOverlay(dp: (Int) -> Int): FrameLayout {
        val overlay = FrameLayout(this)
        val pano = decodeJarBitmap("assets/minecraft/textures/gui/title/background/panorama_0.png")
            ?: decodeJarBitmap("assets/minecraft/textures/gui/title/background/panorama_1.png")
        if (pano != null) {
            val bgImage = ImageView(this).apply {
                setImageBitmap(pano)
                scaleType = ImageView.ScaleType.CENTER_CROP
            }
            overlay.addView(
                bgImage,
                FrameLayout.LayoutParams(
                    ViewGroup.LayoutParams.MATCH_PARENT,
                    ViewGroup.LayoutParams.MATCH_PARENT,
                ),
            )
            val scrim = View(this).apply {
                setBackgroundColor(0x550C1624)
            }
            overlay.addView(
                scrim,
                FrameLayout.LayoutParams(
                    ViewGroup.LayoutParams.MATCH_PARENT,
                    ViewGroup.LayoutParams.MATCH_PARENT,
                ),
            )
        } else {
            overlay.setBackgroundColor(0xFF1A2A3E.toInt())
        }

        val centerCol = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER_HORIZONTAL
        }

        val titleView = TextView(this).apply {
            text = "MINECRAFT"
            setTextColor(0xFFF2F2F2.toInt())
            textSize = 42f
            typeface = Typeface.create(Typeface.MONOSPACE, Typeface.BOLD)
            letterSpacing = 0.08f
            setShadowLayer(6f, 0f, 5f, 0xFF1E1E1E.toInt())
            gravity = Gravity.CENTER
        }
        centerCol.addView(titleView)

        val splashView = TextView(this).apply {
            text = "26.4  •  The Deep Freeze"
            setTextColor(0xFFFFFF55.toInt())
            textSize = 15f
            typeface = Typeface.create(Typeface.MONOSPACE, Typeface.BOLD)
            setShadowLayer(3f, 2f, 2f, 0xFF3F3F00.toInt())
            gravity = Gravity.CENTER
            setPadding(0, dp(2), 0, dp(22))
        }
        centerCol.addView(splashView)

        val btnW = dp(260)
        val btnH = dp(42)

        val singleplayerBtn = makeMcMenuButton("Singleplayer", btnW, btnH) {
            refreshWorldList(dp)
            titleOverlay.visibility = View.GONE
            worldSelectOverlay.visibility = View.VISIBLE
        }
        centerCol.addView(singleplayerBtn, LinearLayout.LayoutParams(btnW, btnH).apply {
            bottomMargin = dp(10)
        })

        val quickPlayBtn = makeMcMenuButton("Quick Play (Deep Freeze)", btnW, btnH) {
            enterWorld("Deep Freeze World", 26_400L)
        }
        centerCol.addView(quickPlayBtn, LinearLayout.LayoutParams(btnW, btnH).apply {
            bottomMargin = dp(10)
        })

        val quitBtn = makeMcMenuButton("Quit Game", btnW, btnH) {
            finish()
        }
        centerCol.addView(quitBtn, LinearLayout.LayoutParams(btnW, btnH))

        overlay.addView(
            centerCol,
            FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
                Gravity.CENTER,
            ),
        )

        val leftFooter = TextView(this).apply {
            text = "Minecraft 26.4 (mc264-engine)"
            setTextColor(0xDDFFFFFF.toInt())
            textSize = 11f
            typeface = Typeface.MONOSPACE
            setShadowLayer(2f, 1f, 1f, Color.BLACK)
        }
        overlay.addView(
            leftFooter,
            FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
                Gravity.BOTTOM or Gravity.START,
            ).apply {
                setMargins(dp(14), 0, 0, dp(10))
            },
        )

        val rightFooter = TextView(this).apply {
            text = "Native Rust / Vulkan"
            setTextColor(0xDDFFFFFF.toInt())
            textSize = 11f
            typeface = Typeface.MONOSPACE
            setShadowLayer(2f, 1f, 1f, Color.BLACK)
        }
        overlay.addView(
            rightFooter,
            FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
                Gravity.BOTTOM or Gravity.END,
            ).apply {
                setMargins(0, 0, dp(14), dp(10))
            },
        )

        return overlay
    }

    private fun buildWorldSelectOverlay(dp: (Int) -> Int): FrameLayout {
        val overlay = FrameLayout(this).apply {
            setBackgroundColor(0xEE181A1F.toInt())
        }

        val col = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER_HORIZONTAL
            setPadding(dp(24), dp(18), dp(24), dp(18))
        }

        val header = TextView(this).apply {
            text = "Select World — Minecraft 26.4"
            setTextColor(Color.WHITE)
            textSize = 18f
            typeface = Typeface.create(Typeface.MONOSPACE, Typeface.BOLD)
            setPadding(0, 0, 0, dp(12))
        }
        col.addView(header)

        val scroll = ScrollView(this)
        worldListContainer = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER_HORIZONTAL
        }
        scroll.addView(worldListContainer)
        col.addView(
            scroll,
            LinearLayout.LayoutParams(dp(420), 0, 1f).apply {
                bottomMargin = dp(12)
            },
        )

        val bottomRow = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER
        }
        val createBtn = makeMcMenuButton("Create New World", dp(190), dp(40)) {
            val seed = System.currentTimeMillis() and 0x7FFFFFFFL
            val name = "World_${(seed % 10000L)}"
            enterWorld(name, seed)
            Mc264NativeBridge.saveWorld(name)
        }
        val backBtn = makeMcMenuButton("Cancel", dp(140), dp(40)) {
            worldSelectOverlay.visibility = View.GONE
            titleOverlay.visibility = View.VISIBLE
        }
        bottomRow.addView(createBtn, LinearLayout.LayoutParams(dp(190), dp(40)).apply {
            rightMargin = dp(12)
        })
        bottomRow.addView(backBtn, LinearLayout.LayoutParams(dp(140), dp(40)))
        col.addView(bottomRow)

        overlay.addView(
            col,
            FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.MATCH_PARENT,
            ),
        )
        return overlay
    }

    private fun refreshWorldList(dp: (Int) -> Int) {
        worldListContainer.removeAllViews()
        val savesDir = if (instanceDir.isNotEmpty()) File(instanceDir, "saves") else null
        val dirs = savesDir?.listFiles()?.filter { it.isDirectory }?.sortedByDescending { it.lastModified() }.orEmpty()
        if (dirs.isEmpty()) {
            val emptyRow = makeMcMenuButton("Deep Freeze Overworld (Default Seed)", dp(360), dp(48)) {
                enterWorld("Deep Freeze World", 26_400L)
                Mc264NativeBridge.saveWorld("Deep Freeze World")
            }
            worldListContainer.addView(
                emptyRow,
                LinearLayout.LayoutParams(dp(360), dp(48)).apply { bottomMargin = dp(8) },
            )
            return
        }
        for (dir in dirs) {
            val name = dir.name
            val seed = abs(name.hashCode().toLong()) + 26_400L
            val row = makeMcMenuButton("$name  •  Survival (26.4)", dp(360), dp(46)) {
                enterWorld(name, seed)
            }
            worldListContainer.addView(
                row,
                LinearLayout.LayoutParams(dp(360), dp(46)).apply { bottomMargin = dp(8) },
            )
        }
    }

    private fun buildPauseOverlay(dp: (Int) -> Int): FrameLayout {
        val overlay = FrameLayout(this).apply {
            setBackgroundColor(0xAA000000.toInt())
        }
        val col = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER_HORIZONTAL
        }
        val title = TextView(this).apply {
            text = "Game Menu"
            setTextColor(Color.WHITE)
            textSize = 20f
            typeface = Typeface.create(Typeface.MONOSPACE, Typeface.BOLD)
            setPadding(0, 0, 0, dp(16))
        }
        col.addView(title)

        val btnW = dp(240)
        val btnH = dp(42)

        col.addView(
            makeMcMenuButton("Back to Game", btnW, btnH) {
                paused = false
                pauseOverlay.visibility = View.GONE
            },
            LinearLayout.LayoutParams(btnW, btnH).apply { bottomMargin = dp(10) },
        )

        col.addView(
            makeMcMenuButton("Save World", btnW, btnH) {
                Mc264NativeBridge.saveWorld(currentWorldName)
                paused = false
                pauseOverlay.visibility = View.GONE
            },
            LinearLayout.LayoutParams(btnW, btnH).apply { bottomMargin = dp(10) },
        )

        col.addView(
            makeMcMenuButton("Save & Quit to Title", btnW, btnH) {
                Mc264NativeBridge.saveWorld(currentWorldName)
                paused = false
                inWorld = false
                pauseOverlay.visibility = View.GONE
                inGameOverlay.visibility = View.GONE
                titleOverlay.visibility = View.VISIBLE
            },
            LinearLayout.LayoutParams(btnW, btnH),
        )

        overlay.addView(
            col,
            FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
                Gravity.CENTER,
            ),
        )
        return overlay
    }

    private fun buildInGameHud(dp: (Int) -> Int): FrameLayout {
        val layer = FrameLayout(this)

        val crosshair = TextView(this).apply {
            text = "+"
            setTextColor(0xDDFFFFFF.toInt())
            textSize = 22f
            typeface = Typeface.MONOSPACE
            gravity = Gravity.CENTER
            isClickable = false
            isFocusable = false
        }
        layer.addView(
            crosshair,
            FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
                Gravity.CENTER,
            ),
        )

        hudView = TextView(this).apply {
            setTextColor(Color.WHITE)
            setBackgroundColor(0x88000000.toInt())
            setPadding(dp(8), dp(5), dp(8), dp(5))
            textSize = 10f
            typeface = Typeface.MONOSPACE
            text = Mc264NativeBridge.getDebugHudText()
            visibility = View.GONE
        }
        layer.addView(
            hudView,
            FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
                Gravity.TOP or Gravity.START,
            ).apply {
                setMargins(dp(10), dp(8), 0, 0)
            },
        )

        val topBar = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER
        }
        val pauseBtn = makeControlButton("||", 0x8826262E.toInt(), dp(38), dp(30))
        pauseBtn.setOnClickListener {
            paused = true
            pauseOverlay.visibility = View.VISIBLE
        }
        val f3Btn = makeControlButton("F3", 0x8826262E.toInt(), dp(38), dp(30))
        f3Btn.setOnClickListener {
            showF3 = !showF3
            hudView.visibility = if (showF3) View.VISIBLE else View.GONE
        }
        topBar.addView(pauseBtn, LinearLayout.LayoutParams(dp(40), dp(30)).apply { rightMargin = dp(6) })
        topBar.addView(f3Btn, LinearLayout.LayoutParams(dp(40), dp(30)))
        layer.addView(
            topBar,
            FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
                Gravity.TOP or Gravity.CENTER_HORIZONTAL,
            ).apply {
                setMargins(0, dp(8), 0, 0)
            },
        )

        val bottomCenter = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER_HORIZONTAL
        }

        selectedLabelView = TextView(this).apply {
            text = hotbarItems[selectedSlotIndex].displayName
            setTextColor(Color.WHITE)
            textSize = 11f
            typeface = Typeface.create(Typeface.MONOSPACE, Typeface.BOLD)
            setShadowLayer(2f, 1f, 1f, Color.BLACK)
            gravity = Gravity.CENTER
        }
        bottomCenter.addView(selectedLabelView, LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.WRAP_CONTENT,
            ViewGroup.LayoutParams.WRAP_CONTENT,
        ).apply { bottomMargin = dp(2) })

        val statusBar = SurvivalStatusBarView(this)
        bottomCenter.addView(statusBar, LinearLayout.LayoutParams(dp(342), dp(14)).apply {
            bottomMargin = dp(3)
        })

        val hotbarRow = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER
            setBackgroundColor(0xAA1C1C1C.toInt())
            setPadding(dp(2), dp(2), dp(2), dp(2))
        }
        hotbarSlots = mutableListOf()
        val slotSize = dp(36)
        hotbarItems.forEachIndexed { idx, item ->
            val slot = FrameLayout(this).apply {
                setPadding(dp(4), dp(4), dp(4), dp(4))
            }
            val bmp = decodeJarBitmap(item.textureEntry, item.tintRgb)
                ?: item.fallbackEntry?.let { decodeJarBitmap(it, item.tintRgb) }
            if (bmp != null) {
                val scaled = Bitmap.createScaledBitmap(bmp, dp(26), dp(26), false)
                val icon = ImageView(this).apply {
                    setImageDrawable(BitmapDrawable(resources, scaled).apply {
                        isFilterBitmap = false
                    })
                    scaleType = ImageView.ScaleType.FIT_CENTER
                }
                slot.addView(icon, FrameLayout.LayoutParams(dp(26), dp(26), Gravity.CENTER))
            } else {
                val swatch = View(this).apply { setBackgroundColor(item.fallbackColor) }
                slot.addView(swatch, FrameLayout.LayoutParams(dp(24), dp(24), Gravity.CENTER))
            }
            slot.setOnClickListener { selectHotbarSlot(idx) }
            hotbarSlots.add(slot)
            hotbarRow.addView(slot, LinearLayout.LayoutParams(slotSize, slotSize).apply {
                setMargins(dp(1), 0, dp(1), 0)
            })
        }
        updateHotbarSelectionVisuals()
        bottomCenter.addView(hotbarRow)

        layer.addView(
            bottomCenter,
            FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
                Gravity.BOTTOM or Gravity.CENTER_HORIZONTAL,
            ).apply {
                setMargins(0, 0, 0, dp(10))
            },
        )

        val joystick = VirtualJoystickView(this) { strafe, forward ->
            moveStrafe = strafe
            moveForward = forward
            syncMoveInput()
        }
        layer.addView(
            joystick,
            FrameLayout.LayoutParams(dp(132), dp(132), Gravity.BOTTOM or Gravity.START).apply {
                setMargins(dp(18), 0, 0, dp(16))
            },
        )

        val actionPad = FrameLayout(this)
        val btnSize = dp(56)
        val gap = dp(8)

        val jumpBtn = makeControlButton("JUMP", 0x772A4D7C.toInt(), btnSize, btnSize)
        jumpBtn.setOnTouchListener { v, event ->
            when (event.actionMasked) {
                MotionEvent.ACTION_DOWN -> {
                    jumpHeld = true
                    v.alpha = 1.0f
                    syncMoveInput()
                }
                MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                    jumpHeld = false
                    v.alpha = 0.75f
                    syncMoveInput()
                }
            }
            true
        }
        actionPad.addView(
            jumpBtn,
            FrameLayout.LayoutParams(btnSize, btnSize, Gravity.BOTTOM or Gravity.END),
        )

        val sneakBtn = makeControlButton("SNEAK", 0x773A3A44.toInt(), btnSize, btnSize)
        sneakBtn.setOnClickListener {
            sneakHeld = !sneakHeld
            sneakBtn.alpha = if (sneakHeld) 1.0f else 0.75f
            syncMoveInput()
        }
        actionPad.addView(
            sneakBtn,
            FrameLayout.LayoutParams(btnSize, btnSize, Gravity.BOTTOM or Gravity.START),
        )

        val breakBtn = makeControlButton("BREAK", 0x777E2E2E.toInt(), btnSize, btnSize)
        breakBtn.setOnClickListener {
            Mc264NativeBridge.blockAction(false)
        }
        actionPad.addView(
            breakBtn,
            FrameLayout.LayoutParams(btnSize, btnSize, Gravity.TOP or Gravity.START),
        )

        val placeBtn = makeControlButton("PLACE", 0x772E6E32.toInt(), btnSize, btnSize)
        placeBtn.setOnClickListener {
            Mc264NativeBridge.blockAction(true)
        }
        actionPad.addView(
            placeBtn,
            FrameLayout.LayoutParams(btnSize, btnSize, Gravity.TOP or Gravity.END),
        )

        val padSpan = btnSize * 2 + gap
        layer.addView(
            actionPad,
            FrameLayout.LayoutParams(padSpan, padSpan, Gravity.BOTTOM or Gravity.END).apply {
                setMargins(0, 0, dp(18), dp(16))
            },
        )

        return layer
    }

    private fun selectHotbarSlot(index: Int) {
        selectedSlotIndex = index.coerceIn(0, hotbarItems.lastIndex)
        val item = hotbarItems[selectedSlotIndex]
        Mc264NativeBridge.setSelectedBlock(item.blockId)
        selectedLabelView.text = item.displayName
        updateHotbarSelectionVisuals()
    }

    private fun updateHotbarSelectionVisuals() {
        hotbarSlots.forEachIndexed { idx, slot ->
            val selected = idx == selectedSlotIndex
            slot.background = GradientDrawable().apply {
                setColor(if (selected) 0xAA555555.toInt() else 0x882B2B2B.toInt())
                setStroke(if (selected) 4 else 2, if (selected) Color.WHITE else 0xFF666666.toInt())
            }
        }
    }

    private fun enterWorld(worldName: String, seed: Long) {
        currentWorldName = worldName
        Mc264NativeBridge.spawnSingleplayerWorld(seed)
        Mc264NativeBridge.setSelectedBlock(hotbarItems[selectedSlotIndex].blockId)
        inWorld = true
        paused = false
        titleOverlay.visibility = View.GONE
        worldSelectOverlay.visibility = View.GONE
        pauseOverlay.visibility = View.GONE
        inGameOverlay.visibility = View.VISIBLE
        hudView.text = Mc264NativeBridge.getDebugHudText()
    }

    private fun makeMcMenuButton(label: String, widthPx: Int, heightPx: Int, onClick: () -> Unit): TextView {
        val bg = GradientDrawable().apply {
            setColor(0xFF6E6E6E.toInt())
            setStroke(3, 0xFFB8B8B8.toInt())
        }
        return TextView(this).apply {
            text = label
            setTextColor(Color.WHITE)
            textSize = 14f
            typeface = Typeface.create(Typeface.MONOSPACE, Typeface.BOLD)
            setShadowLayer(2f, 2f, 2f, 0xFF282828.toInt())
            gravity = Gravity.CENTER
            background = bg
            minimumWidth = widthPx
            minimumHeight = heightPx
            setOnClickListener { onClick() }
        }
    }

    private fun makeControlButton(label: String, bgColor: Int, widthPx: Int, heightPx: Int): TextView {
        val bg = GradientDrawable().apply {
            setColor(bgColor)
            cornerRadius = heightPx * 0.18f
            setStroke(2, 0x88FFFFFF.toInt())
        }
        return TextView(this).apply {
            text = label
            setTextColor(Color.WHITE)
            textSize = 11f
            typeface = Typeface.DEFAULT_BOLD
            gravity = Gravity.CENTER
            background = bg
            alpha = 0.75f
            minimumWidth = widthPx
            minimumHeight = heightPx
        }
    }

    private fun enableImmersiveMode() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            window.insetsController?.let { controller ->
                controller.hide(WindowInsets.Type.statusBars() or WindowInsets.Type.navigationBars())
                controller.systemBarsBehavior =
                    WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
            }
        }
    }

    private fun syncMoveInput() {
        Mc264NativeBridge.setMoveInput(moveStrafe, moveForward, jumpHeld, sneakHeld)
    }

    private fun handleLookTouch(event: MotionEvent): Boolean {
        if (!inWorld || paused) return true
        when (event.actionMasked) {
            MotionEvent.ACTION_DOWN -> {
                lookPointerId = event.getPointerId(0)
                lastLookX = event.getX(0)
                lastLookY = event.getY(0)
            }
            MotionEvent.ACTION_POINTER_DOWN -> {
                if (lookPointerId == MotionEvent.INVALID_POINTER_ID) {
                    val idx = event.actionIndex
                    lookPointerId = event.getPointerId(idx)
                    lastLookX = event.getX(idx)
                    lastLookY = event.getY(idx)
                }
            }
            MotionEvent.ACTION_MOVE -> {
                val idx = event.findPointerIndex(lookPointerId)
                if (idx >= 0) {
                    val x = event.getX(idx)
                    val y = event.getY(idx)
                    val dx = x - lastLookX
                    val dy = y - lastLookY
                    lastLookX = x
                    lastLookY = y
                    Mc264NativeBridge.pushPointerDelta(dx, dy)
                }
            }
            MotionEvent.ACTION_POINTER_UP -> {
                val idx = event.actionIndex
                if (event.getPointerId(idx) == lookPointerId) {
                    lookPointerId = MotionEvent.INVALID_POINTER_ID
                }
            }
            MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                lookPointerId = MotionEvent.INVALID_POINTER_ID
            }
        }
        return true
    }

    override fun onResume() {
        super.onResume()
        enableImmersiveMode()
        running = true
        Choreographer.getInstance().postFrameCallback(this)
    }

    override fun onPause() {
        running = false
        Choreographer.getInstance().removeFrameCallback(this)
        super.onPause()
    }

    override fun surfaceCreated(holder: SurfaceHolder) {
        val frame = holder.surfaceFrame
        if (frame.width() > 1 && frame.height() > 1) {
            Mc264NativeBridge.attachSurface(holder.surface, frame.width(), frame.height())
            surfaceAttached = true
            hudView.text = Mc264NativeBridge.getDebugHudText()
        }
    }

    override fun surfaceChanged(holder: SurfaceHolder, format: Int, width: Int, height: Int) {
        if (width <= 1 || height <= 1) return
        if (!surfaceAttached) {
            Mc264NativeBridge.attachSurface(holder.surface, width, height)
            surfaceAttached = true
            hudView.text = Mc264NativeBridge.getDebugHudText()
        } else {
            Mc264NativeBridge.resizeSurface(width, height)
        }
    }

    override fun surfaceDestroyed(holder: SurfaceHolder) {
        surfaceAttached = false
        Mc264NativeBridge.onSurfaceDestroyed()
    }

    override fun doFrame(frameTimeNanos: Long) {
        if (!running) return
        if (inWorld && !paused) {
            Mc264NativeBridge.stepFrame()
            frameCounter += 1L
            if (showF3 && frameCounter % 10L == 0L) {
                hudView.text = Mc264NativeBridge.getDebugHudText()
            }
        }
        Choreographer.getInstance().postFrameCallback(this)
    }

    override fun onKeyDown(keyCode: Int, event: KeyEvent?): Boolean {
        Mc264NativeBridge.pushKeyEvent(keyCode, true)
        return super.onKeyDown(keyCode, event)
    }

    override fun onKeyUp(keyCode: Int, event: KeyEvent?): Boolean {
        Mc264NativeBridge.pushKeyEvent(keyCode, false)
        return super.onKeyUp(keyCode, event)
    }

    private class SurvivalStatusBarView(context: Context) : View(context) {
        private val heartFill = Paint(Paint.ANTI_ALIAS_FLAG).apply { color = 0xFFE52521.toInt() }
        private val heartBorder = Paint(Paint.ANTI_ALIAS_FLAG).apply {
            color = 0xFF1A0000.toInt()
            style = Paint.Style.STROKE
            strokeWidth = 2f
        }
        private val foodFill = Paint(Paint.ANTI_ALIAS_FLAG).apply { color = 0xFFC57B3B.toInt() }
        private val foodBorder = Paint(Paint.ANTI_ALIAS_FLAG).apply {
            color = 0xFF2B1404.toInt()
            style = Paint.Style.STROKE
            strokeWidth = 2f
        }

        override fun onDraw(canvas: Canvas) {
            val h = height.toFloat()
            val size = (h * 0.78f).coerceAtLeast(6f)
            val gap = size * 0.25f
            for (i in 0 until 10) {
                val x = i * (size + gap) + 2f
                val r = Rect(x.toInt(), 2, (x + size).toInt(), (2 + size).toInt())
                canvas.drawRect(r, heartFill)
                canvas.drawRect(r, heartBorder)
            }
            for (i in 0 until 10) {
                val x = width - (i + 1) * (size + gap) - 2f
                val r = Rect(x.toInt(), 2, (x + size).toInt(), (2 + size).toInt())
                canvas.drawRect(r, foodFill)
                canvas.drawRect(r, foodBorder)
            }
        }
    }

    private class VirtualJoystickView(
        context: Context,
        private val onMove: (strafe: Float, forward: Float) -> Unit,
    ) : View(context) {
        private val ringPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
            color = 0x5522222A
            style = Paint.Style.FILL
        }
        private val strokePaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
            color = 0x88FFFFFF.toInt()
            style = Paint.Style.STROKE
            strokeWidth = 3f
        }
        private val knobPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
            color = 0xAAFFFFFF.toInt()
            style = Paint.Style.FILL
        }
        private var knobX: Float = 0f
        private var knobY: Float = 0f

        override fun onDraw(canvas: Canvas) {
            val cx = width * 0.5f
            val cy = height * 0.5f
            val outerR = (minOf(width, height) * 0.45f)
            val knobR = outerR * 0.38f
            canvas.drawCircle(cx, cy, outerR, ringPaint)
            canvas.drawCircle(cx, cy, outerR, strokePaint)
            canvas.drawCircle(cx + knobX, cy + knobY, knobR, knobPaint)
        }

        override fun onTouchEvent(event: MotionEvent): Boolean {
            val cx = width * 0.5f
            val cy = height * 0.5f
            val maxR = (minOf(width, height) * 0.36f).coerceAtLeast(1f)
            when (event.actionMasked) {
                MotionEvent.ACTION_DOWN, MotionEvent.ACTION_MOVE -> {
                    val dx = event.x - cx
                    val dy = event.y - cy
                    val dist = hypot(dx, dy)
                    val clamped = if (dist > maxR) maxR / dist else 1f
                    knobX = dx * clamped
                    knobY = dy * clamped
                    onMove((knobX / maxR).coerceIn(-1f, 1f), (-knobY / maxR).coerceIn(-1f, 1f))
                    invalidate()
                }
                MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                    knobX = 0f
                    knobY = 0f
                    onMove(0f, 0f)
                    invalidate()
                }
            }
            return true
        }
    }

    companion object {
        const val EXTRA_JAR_PATH = "mc264_jar_path"
        const val EXTRA_INSTANCE_DIR = "mc264_instance_dir"
        const val EXTRA_SESSION_FILE = "mc264_session_file"
    }
}
