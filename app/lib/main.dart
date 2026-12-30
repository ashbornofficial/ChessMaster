import 'dart:async';
import 'dart:io' show Platform, ProcessSignal;
import 'dart:ui' show AppExitResponse;

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import 'desktop_platform.dart';
import 'diagnostics.dart';
import 'pilot_controller.dart';
import 'update_check.dart';
import 'update_dialog.dart';
import 'widgets/archive_dashboard.dart';
import 'widgets/candidate_lines.dart';
import 'widgets/eval_bar.dart';
import 'widgets/eval_chart.dart';
import 'widgets/game_history.dart';
import 'widgets/hotkey_recorder.dart';
import 'widgets/hud_strip.dart';
import 'widgets/mini_board.dart';
import 'widgets/mistake_replay.dart';
import 'widgets/settings_dialog.dart';
import 'widgets/shortcuts_dialog.dart';
import 'widgets/sparring_board.dart';
import 'widgets/studio_components.dart';
import 'widgets/theme.dart';
import 'widgets/theme_picker.dart';
import 'widgets/update_notice.dart';

void main() {
  WidgetsFlutterBinding.ensureInitialized();
  installErrorReporting();
  runApp(const ChessPilotApp());
}

class ChessPilotApp extends StatefulWidget {
  final PilotController? controller;
  const ChessPilotApp({super.key, this.controller});
  @override
  State<ChessPilotApp> createState() => _ChessPilotAppState();
}

class _ChessPilotAppState extends State<ChessPilotApp> {
  AppThemePreset themePreset = ChessPalette.loadSavedPreset();

  @override
  Widget build(BuildContext context) => MaterialApp(
    title: 'ChessMaster',
    debugShowCheckedModeBanner: false,
    theme: buildChessPilotTheme(themePreset),
    home: PilotControls(
      controller: widget.controller,
      themePreset: themePreset,
      onThemeChanged: (preset) {
        ChessPalette.savePreset(preset);
        setState(() => themePreset = preset);
      },
    ),
  );
}

class PilotControls extends StatefulWidget {
  final PilotController? controller;
  final AppThemePreset themePreset;
  final ValueChanged<AppThemePreset>? onThemeChanged;
  const PilotControls({
    super.key,
    this.controller,
    this.themePreset = AppThemePreset.graphite,
    this.onThemeChanged,
  });
  @override
  State<PilotControls> createState() => _PilotControlsState();
}

class _PilotControlsState extends State<PilotControls> {
  late final PilotController controller;
  late final AppLifecycleListener lifecycle;
  final playKey = GlobalKey();
  bool requestingPlay = false;
  bool? setupWindow;
  int? setupHeight;
  final setupKey = GlobalKey();
  UpdateInfo? update;
  bool updateDismissed = false;
  String? updateFailure;

  String? selectedHintMove;
  int? selectedPly;
  bool hudMode = false;

  void showUpdate(UpdateInfo info) => showDialog<void>(
    context: context,
    barrierDismissible: false,
    builder: (_) => UpdateDialog(
      controller: controller,
      update: info,
      previousFailure: updateFailure,
    ),
  );

  Widget _updateNotice(UpdateInfo info) => UpdateNoticeBanner(
    onUpdate: () => showUpdate(info),
    onDismiss: () => setState(() => updateDismissed = true),
  );

  Future<void> play({bool returnPointer = true}) async {
    if (!canPlay || requestingPlay) return;
    requestingPlay = true;
    final generation = controller.state!['generation'];
    Map<String, dynamic>? target;
    try {
      final box = playKey.currentContext?.findRenderObject();
      if (returnPointer &&
          !controller.isAndroid &&
          box is RenderBox &&
          box.hasSize) {
        try {
          target = await DesktopPlatform.returnTarget(
            box.localToGlobal(box.size.center(Offset.zero)),
          );
        } catch (error, stack) {
          FlutterError.reportError(
            FlutterErrorDetails(
              exception: error,
              stack: stack,
              context: ErrorDescription('reading the pointer return target'),
            ),
          );
        }
      }
      if (Platform.isMacOS) await DesktopPlatform.focusBoard();
      if (mounted && canPlay && generation == controller.state!['generation']) {
        controller.command('play', {'return_target': ?target});
      }
    } finally {
      requestingPlay = false;
    }
  }

  String? get color => switch (controller.state?['color']) {
    'w' => 'White',
    'b' => 'Black',
    _ => controller.state?['auto_color'] == true ? 'Auto' : null,
  };
  String get mode => controller.state!['mode'] as String;
  int get depth => controller.state!['depth'] as int;
  double get delay => (controller.state!['delay'] as num).toDouble();
  bool get kingside => controller.state!['kingside'] as bool;
  bool get queenside => controller.state!['queenside'] as bool;
  bool get canPlay =>
      color != null &&
      controller.state!['game_result'] == null &&
      controller.state!['auto_mode'] != true &&
      controller.state!['busy'] != true &&
      controller.state!['engine_ready'] == true &&
      controller.state!['automation_ready'] == true;
  bool get autoMode => controller.state!['auto_mode'] == true;
  bool get coachMode => controller.state!['coach_mode'] == true;
  bool get canStartCoach =>
      !busy &&
      !autoMode &&
      controller.state!['engine_ready'] == true &&
      controller.state!['capture_ready'] == true;
  bool get canStartAuto =>
      canPlay && controller.state!['auto_available'] == true;

  void toggleCoach() {
    if (coachMode) {
      controller.setCoach(false);
    } else if (canStartCoach) {
      controller.setCoach(true);
    }
  }

  Timer? hotkeys;
  List<StreamSubscription<ProcessSignal>> signals = const [];
  void toggleAuto() => setAuto(!autoMode);
  Future<void> setAuto(bool enabled) async {
    if (enabled ? !canStartAuto : !autoMode) return;
    if (enabled && Platform.isMacOS) await DesktopPlatform.focusBoard();
    if (!mounted) return;
    controller.command('set_auto', {'enabled': enabled});
  }

  void selectColor(String value) => controller.configure({
    'color': switch (value) {
      'White' => 'w',
      'Black' => 'b',
      _ => 'auto',
    },
  });
  void changeColor() {
    controller.command('stop');
    controller.configure({'color': null});
  }

  void newGame() {
    if (controller.state?['auto_color'] != true) return changeColor();
    controller.command('stop');
    controller.configure({'color': 'auto'});
  }

  void refresh() {
    if (!mounted) return;
    setState(() {});
    WidgetsBinding.instance.addPostFrameCallback((_) => _syncSetupWindow());
  }

  void _syncSetupWindow() {
    // Desktop window stays fixed-size; avoid shrinking during setup/download
    // so controls and header options remain visible at all times.
    return;
  }

  @override
  void initState() {
    super.initState();
    controller = widget.controller ?? PilotController();
    controller.addListener(refresh);
    controller.initialize();
    if (widget.controller == null &&
        !Platform.environment.containsKey('FLUTTER_TEST')) {
      Future.delayed(const Duration(seconds: 5), () async {
        updateFailure = await controller.lastUpdateFailure();
        await controller.clearOldUpdates();
        return checkForUpdate();
      }).then((found) {
        if (mounted && found != null) {
          setState(() => update = found);
          final idle =
              controller.state?['busy'] != true &&
              controller.state?['auto_mode'] != true;
          if (idle) showUpdate(found);
        }
      });
    }
    if (!controller.isAndroid &&
        !Platform.environment.containsKey('FLUTTER_TEST')) {
      hotkeys = Timer.periodic(const Duration(milliseconds: 100), (_) {
        if (!mounted || controller.state == null) return;
        final open = ModalRoute.of(context)?.isCurrent ?? true;
        for (final key in controller.takeHotkeys()) {
          switch (key) {
            case 'play':
              if (open) play(returnPointer: false);
            case 'auto':
              if (open || autoMode) toggleAuto();
            case 'stop':
              controller.command('stop');
          }
        }
      });
      if (Platform.isLinux) {
        signals = [
          ProcessSignal.sigusr1.watch().listen((_) {
            if (mounted && controller.state != null) {
              play(returnPointer: false);
            }
          }),
          ProcessSignal.sigusr2.watch().listen((_) {
            if (mounted && controller.state != null) toggleAuto();
          }),
        ];
      }
    }
    lifecycle = AppLifecycleListener(
      onExitRequested: () async {
        if (controller.isAndroid) return AppExitResponse.exit;
        controller.command('stop');
        try {
          await controller.close();
          return AppExitResponse.exit;
        } catch (error, stack) {
          controller.error = 'Cannot close ChessMaster: $error';
          refresh();
          FlutterError.reportError(
            FlutterErrorDetails(
              exception: error,
              stack: stack,
              context: ErrorDescription('waiting for native shutdown'),
            ),
          );
          return AppExitResponse.cancel;
        }
      },
    );
  }

  @override
  void dispose() {
    hotkeys?.cancel();
    for (final signal in signals) {
      signal.cancel();
    }
    lifecycle.dispose();
    controller.removeListener(refresh);
    if (widget.controller == null) controller.dispose();
    super.dispose();
  }

  bool get busy => controller.state!['busy'] == true;
  bool get _showSetup {
    if (controller.isAndroid) {
      return controller.setupAttempted &&
          controller.state!['engine_ready'] != true;
    }
    return controller.state!['download'] != null ||
        busy && _setupOperation ||
        controller.setupAttempted &&
            (controller.state!['engine_ready'] != true ||
                !controller.isAndroid &&
                    controller.state!['capture_ready'] != true) ||
        controller.error != null && controller.state!['capture_ready'] != true;
  }

  bool get _compactSetup => false;

  bool get _setupOperation {
    final operation = controller.state!['operation'] as String? ?? '';
    return operation.startsWith('initialize') &&
        operation != 'initialize_human';
  }

  Widget _header() {
    final p = ChessPalette.of(context);
    return GlassPanel(
      borderRadius: 10,
      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 7),
      child: Row(
        children: [
          if (color != null)
            StudioIconButton(
              icon: Icons.arrow_back_rounded,
              tooltip: 'Back to the color screen (Esc)',
              onPressed: changeColor,
              size: controller.isAndroid ? 38 : 28,
            )
          else
            const BrandMark(size: 28),
          const SizedBox(width: 9),
          const Expanded(
            child: FittedBox(
              alignment: Alignment.centerLeft,
              fit: BoxFit.scaleDown,
              child: Text(
                'ChessMaster',
                style: TextStyle(
                  color: Color(0xffeceef2),
                  fontSize: 16.5,
                  fontWeight: FontWeight.w700,
                  letterSpacing: -0.35,
                ),
              ),
            ),
          ),
          const SizedBox(width: 4),
          if (!controller.isAndroid) ...[
            StudioIconButton(
              icon: hudMode
                  ? Icons.open_in_full_rounded
                  : Icons.view_compact_alt_outlined,
              tooltip: hudMode ? 'Full panel' : 'Compact HUD strip',
              active: hudMode,
              onPressed: () => setState(() => hudMode = !hudMode),
              size: 28,
            ),
            const SizedBox(width: 4),
          ],
          if (widget.onThemeChanged != null) ...[
            StudioIconButton(
              icon: Icons.palette_outlined,
              tooltip: 'Appearance / themes',
              color: p.accent,
              onPressed: () => showDialog<void>(
                context: context,
                builder: (_) => ThemePickerDialog(
                  current: widget.themePreset,
                  onSelected: widget.onThemeChanged!,
                ),
              ),
              size: 28,
            ),
            const SizedBox(width: 4),
          ],
          if (!controller.isAndroid) ...[
            StudioIconButton(
              icon: Icons.tune_rounded,
              tooltip: 'Advanced settings',
              onPressed: () => showDialog<void>(
                context: context,
                builder: (_) => AdvancedSettingsDialog(controller: controller),
              ),
              size: 28,
            ),
            const SizedBox(width: 4),
          ],
          StudioIconButton(
            icon: controller.isAndroid
                ? Icons.help_outline
                : Icons.keyboard_outlined,
            tooltip: controller.isAndroid ? 'Help and logs' : 'Shortcuts',
            onPressed: () => showDialog<void>(
              context: context,
              builder: (_) => ShortcutsDialog(controller: controller),
            ),
            size: controller.isAndroid ? 36 : 28,
          ),
          if (controller.isAndroid) ...[
            const SizedBox(width: 4),
            StudioIconButton(
              icon: Icons.close_rounded,
              tooltip: 'Stop sharing and exit',
              color: p.threat,
              onPressed: () => controller.platformAction('exit'),
              size: 36,
            ),
          ],
        ],
      ),
    );
  }

  Widget _setup() {
    WidgetsBinding.instance.addPostFrameCallback((_) => _syncSetupWindow());
    final p = ChessPalette.of(context);
    final download = controller.state!['download'] as Map?;
    final engineReady = controller.state!['engine_ready'] == true;
    final hasError = controller.error != null;
    final accent = hasError ? p.threat : p.accent;
    return GlassPanel(
      key: setupKey,
      borderRadius: 16,
      blur: 16,
      opacity: 0.56,
      padding: const EdgeInsets.all(16),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
            Row(
              children: [
                const BrandMark(size: 32),
                const SizedBox(width: 10),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        hasError
                            ? 'Setup needs attention'
                            : engineReady
                            ? 'Preparing screen capture'
                            : 'Preparing Stockfish',
                        style: const TextStyle(
                          fontSize: 15,
                          fontWeight: FontWeight.w700,
                        ),
                      ),
                      Text(
                        controller.error ??
                            download?['stage'] as String? ??
                            controller.state!['status'] as String,
                        maxLines: 2,
                        overflow: TextOverflow.ellipsis,
                        style: const TextStyle(
                          color: Colors.white60,
                          fontSize: 11.5,
                        ),
                      ),
                    ],
                  ),
                ),
                LiveStatusDot(color: accent, pulsing: busy && !hasError),
              ],
            ),
            if (download != null) ...[
              if (download['cpu'] != null) ...[
                const SizedBox(height: 10),
                MetricPill('${download['cpu']}', color: Colors.white60),
              ],
              const SizedBox(height: 12),
              ClipRRect(
                borderRadius: BorderRadius.circular(6),
                child: LinearProgressIndicator(
                  minHeight: 7,
                  backgroundColor: p.surfaceElevated,
                  color: p.accent,
                  value:
                      download['total'] is num && (download['total'] as num) > 0
                      ? ((download['downloaded'] as num? ?? 0) /
                                (download['total'] as num))
                            .clamp(0, 1)
                            .toDouble()
                      : null,
                ),
              ),
              const SizedBox(height: 9),
              Wrap(
                spacing: 6,
                runSpacing: 5,
                children: [
                  if (download['total'] != null)
                    MetricPill(
                      '${((download['downloaded'] as num? ?? 0) / 1048576).toStringAsFixed(1)} / ${((download['total'] as num) / 1048576).toStringAsFixed(1)} MB',
                    ),
                  if (download['bytes_per_second'] case final num speed)
                    MetricPill(
                      '${(speed / 1048576).toStringAsFixed(1)} MB/s',
                      color: p.info,
                    ),
                  if (download['total'] is num &&
                      (download['total'] as num) > 0)
                    MetricPill(
                      '${(((download['downloaded'] as num? ?? 0) / (download['total'] as num)) * 100).clamp(0, 100).round()}%',
                      color: p.accent,
                    ),
                ],
              ),
            ] else if (busy) ...[
              const SizedBox(height: 12),
              ClipRRect(
                borderRadius: BorderRadius.circular(6),
                child: LinearProgressIndicator(
                  minHeight: 6,
                  backgroundColor: p.surfaceElevated,
                  color: p.accent,
                ),
              ),
            ],
            const SizedBox(height: 12),
            Align(
              alignment: Alignment.centerRight,
              child: OutlinedButton(
                onPressed: busy
                    ? () => controller.command('stop')
                    : () => controller.command(
                        engineReady ? 'initialize_capture' : 'initialize',
                      ),
                child: Text(busy ? 'Cancel' : 'Try again'),
              ),
            ),
          ],
        ),
      );
  }

  Future<void> _enablePhoneTouch() async {
    final allowed = await showDialog<bool>(
      context: context,
      builder: (dialogContext) => AlertDialog(
        title: const Text('Touch control for chess moves'),
        content: const SingleChildScrollView(
          child: Text(
            'ChessMaster uses Android Accessibility to tap and drag chess pieces when you start Play or Auto. '
            'The touch service does not read accessibility window text.\n\n'
            'Screen sharing is a separate permission. Captured images are processed on your device. '
            'Stop pauses moves; Exit also ends screen sharing.\n\n'
            'Continue to Android settings, then choose ChessMaster touch control. You can disable it there at any time.',
          ),
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(dialogContext, false),
            child: const Text('Cancel'),
          ),
          FilledButton(
            onPressed: () => Navigator.pop(dialogContext, true),
            child: const Text('Continue'),
          ),
        ],
      ),
    );
    if (allowed == true && mounted) {
      await controller.platformAction('enableTouch');
    }
  }

  Widget _phoneSetup() {
    final touch = controller.platformState?['touch'] == true;
    final sharing = controller.platformState?['capture'] == true;
    final ready = sharing && controller.state!['capture_ready'] == true;
    final preparing =
        busy && controller.state!['operation'] == 'initialize_capture';
    final failure =
        controller.platformState?['error'] as String? ?? controller.error;
    return Card(
      child: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Text(
              !touch
                  ? 'Enable touch control'
                  : ready
                  ? 'Ready for your board'
                  : preparing
                  ? 'Preparing screen capture'
                  : sharing
                  ? 'Restart screen sharing'
                  : 'Share your board',
              style: const TextStyle(fontWeight: FontWeight.w600),
            ),
            const SizedBox(height: 6),
            Text(
              !touch
                  ? 'Allow ChessMaster to tap and drag chess pieces. Turn on ChessMaster touch control in Android Accessibility.'
                  : ready
                  ? 'Switch to your board. Use the movable bubble for Play, Auto and Stop.'
                  : preparing
                  ? 'Checking the shared display and board detector…'
                  : sharing
                  ? failure ??
                        'Capture is not ready. Restart sharing to reconnect your display.'
                  : 'Share your entire display so ChessMaster can read the board. Allow notifications for visible Stop and Exit controls while sharing.',
              style: const TextStyle(fontSize: 13, color: Colors.white70),
            ),
            const SizedBox(height: 10),
            if (!touch) ...[
              OutlinedButton(
                onPressed: _enablePhoneTouch,
                child: const Text('Open accessibility settings'),
              ),
              ExpansionTile(
                tilePadding: EdgeInsets.zero,
                title: const Text(
                  "Can't enable touch control?",
                  style: TextStyle(fontSize: 13),
                ),
                children: [
                  const Text(
                    'If Android shows “Restricted setting”, open ChessMaster App info, tap the three-dot menu, '
                    'and choose Allow restricted settings if you trust this installation. '
                    'If the menu is missing, open Settings → Apps → App management (or See all apps) → ChessMaster yourself. '
                    'Some phones hide this menu when App info is opened from a shortcut. '
                    'Then return to Accessibility and enable ChessMaster touch control.\n\n'
                    'The option varies by phone and may be unavailable on managed devices. '
                    'ChessMaster cannot enable this permission for you.',
                    style: TextStyle(fontSize: 13, color: Colors.white70),
                  ),
                  TextButton.icon(
                    onPressed: () => controller.platformAction('appInfo'),
                    icon: const Icon(Icons.info_outline),
                    label: const Text('Open ChessMaster App info'),
                  ),
                ],
              ),
            ] else ...[
              const Text(
                'Touch control enabled',
                style: TextStyle(fontSize: 12, color: Color(0xff81c784)),
              ),
              const SizedBox(height: 6),
              OutlinedButton(
                onPressed: preparing
                    ? null
                    : () async {
                        if (sharing) {
                          await controller.platformAction('stopCapture');
                        }
                        if (!sharing || !ready) {
                          await controller.platformAction('startCapture');
                        }
                      },
                child: Text(
                  sharing
                      ? ready
                            ? 'Stop screen sharing'
                            : 'Restart screen sharing'
                      : 'Share entire display',
                ),
              ),
            ],
          ],
        ),
      ),
    );
  }

  Widget _checkbox(String label, bool value, ValueChanged<bool>? changed) =>
      CheckboxListTile(
        title: Text(label, style: const TextStyle(fontSize: 14)),
        value: value,
        onChanged: changed == null ? null : (value) => changed(value!),
        controlAffinity: ListTileControlAffinity.leading,
        contentPadding: EdgeInsets.zero,
        dense: true,
        visualDensity: controller.isAndroid
            ? VisualDensity.standard
            : const VisualDensity(horizontal: -4, vertical: -4),
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(5)),
      );

  bool get maia => controller.state!['engine'] == 'maia';
  int get rating => (controller.state!['rating'] as num?)?.toInt() ?? 1500;
  String _ratingLabel(int value) => switch (value) {
    <= 1000 => 'Under 1100',
    >= 2000 => '2000+',
    _ => '$value',
  };
  String _ratingTier(int value) => switch (value) {
    <= 1000 => 'Beginner',
    <= 1200 => 'Casual',
    <= 1400 => 'Club',
    <= 1600 => 'Intermediate',
    <= 1800 => 'Advanced',
    < 2000 => 'Expert',
    _ => 'Master',
  };

  Widget _engineControl() {
    final p = ChessPalette.of(context);
    final activeAccent = maia ? p.maia : p.accent;
    return Container(
      padding: const EdgeInsets.all(12),
      decoration: BoxDecoration(
        color: p.canvas.withValues(alpha: 0.5),
        borderRadius: BorderRadius.circular(12),
        border: Border.all(color: p.border),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          SegmentedButton<String>(
            style: SegmentedButton.styleFrom(
              shape: RoundedRectangleBorder(
                borderRadius: BorderRadius.circular(9),
              ),
              minimumSize: Size(0, controller.isAndroid ? 44 : 36),
            ),
            showSelectedIcon: false,
            segments: const [
              ButtonSegment(
                value: 'stockfish',
                icon: Icon(Icons.memory_rounded, size: 15),
                label: Text('Stockfish'),
                tooltip: 'Plays the strongest move',
              ),
              ButtonSegment(
                value: 'maia',
                icon: Icon(Icons.psychology_outlined, size: 15),
                label: Text('Maia'),
                tooltip: 'Plays like a human at the chosen rating',
              ),
            ],
            selected: {maia ? 'maia' : 'stockfish'},
            onSelectionChanged: (value) =>
                controller.configure({'engine': value.single}),
          ),
          const SizedBox(height: 12),
          Row(
            children: [
              Expanded(
                child: Text(
                  maia ? 'Maia rating:' : 'Stockfish Depth:',
                  style: const TextStyle(
                    fontSize: 12.5,
                    fontWeight: FontWeight.w600,
                    color: Colors.white70,
                  ),
                ),
              ),
              Container(
                padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 3),
                decoration: BoxDecoration(
                  color: activeAccent.withValues(alpha: 0.14),
                  borderRadius: BorderRadius.circular(7),
                  border: Border.all(
                    color: activeAccent.withValues(alpha: 0.35),
                  ),
                ),
                child: Text(
                  maia
                      ? '${_ratingLabel(rating)} · ${_ratingTier(rating)}'
                      : 'Depth $depth',
                  style: TextStyle(
                    fontSize: 11,
                    fontWeight: FontWeight.w800,
                    fontFamily: 'monospace',
                    color: activeAccent,
                  ),
                ),
              ),
            ],
          ),
          const SizedBox(height: 4),
          SliderTheme(
            data: Theme.of(context).sliderTheme.copyWith(
              activeTrackColor: activeAccent,
              overlayColor: activeAccent.withValues(alpha: 0.18),
            ),
            child: SizedBox(
              height: controller.isAndroid ? 44 : 30,
              child: maia
                  ? Slider(
                      padding: const EdgeInsets.symmetric(horizontal: 6),
                      min: 1000,
                      max: 2000,
                      divisions: 10,
                      value: rating.toDouble(),
                      semanticFormatterCallback: (value) =>
                          'Rating ${_ratingLabel(value.round())}',
                      onChanged: (value) =>
                          controller.configure({'rating': value.round()}),
                    )
                  : Slider(
                      padding: const EdgeInsets.symmetric(horizontal: 6),
                      min: controller.isAndroid ? 8 : 10,
                      max: 30,
                      divisions: controller.isAndroid ? 22 : 20,
                      value: depth.toDouble(),
                      semanticFormatterCallback: (value) =>
                          'Depth ${value.round()}',
                      onChanged: (value) =>
                          controller.configure({'depth': value.round()}),
                    ),
            ),
          ),
          Text(
            maia ? 'Plays like: ${_ratingLabel(rating)}' : 'Depth: $depth',
            textAlign: TextAlign.center,
            style: const TextStyle(fontSize: 11, color: Colors.white54),
          ),
          if (maia) _maiaStatus(),
        ],
      ),
    );
  }

  Widget _maiaStatus() {
    final human = controller.state!['human'] as Map? ?? const {};
    if (human['ready'] == true) return const SizedBox.shrink();
    final progress = controller.humanProgress;
    final size = ((human['size'] as num?) ?? 0) / 1048576;
    final failed =
        controller.humanError ??
        (!busy && progress == null && controller.error != null
            ? 'Maia could not be set up.'
            : null);
    return Padding(
      padding: const EdgeInsets.only(top: 8),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          if (progress != null) ...[
            LinearProgressIndicator(value: progress),
            const SizedBox(height: 4),
          ],
          Row(
            children: [
              Expanded(
                child: Text(
                  failed ??
                      (progress != null
                          ? 'Downloading Maia: ${(progress * size).toStringAsFixed(1)} / ${size.toStringAsFixed(1)} MB'
                          : 'Preparing Maia (one-time ${size.round()} MB download)...'),
                  style: TextStyle(
                    fontSize: 12,
                    color: failed != null
                        ? Theme.of(context).colorScheme.error
                        : Colors.white70,
                  ),
                ),
              ),
              if (failed != null)
                TextButton(
                  onPressed: controller.retryHuman,
                  child: const Text('Try again'),
                ),
            ],
          ),
        ],
      ),
    );
  }

  Widget _delayControl() {
    final p = ChessPalette.of(context);
    return Wrap(
      alignment: WrapAlignment.spaceBetween,
      crossAxisAlignment: WrapCrossAlignment.center,
      spacing: 12,
      runSpacing: 8,
      children: [
        const Row(
          mainAxisSize: MainAxisSize.min,
          children: [
            Icon(Icons.timer_outlined, size: 15, color: Colors.white60),
            SizedBox(width: 6),
            Flexible(
              child: Text(
                'Screenshot delay',
                style: TextStyle(fontSize: 13, fontWeight: FontWeight.w500),
              ),
            ),
          ],
        ),
        DecoratedBox(
          decoration: BoxDecoration(
            color: p.surfaceElevated,
            borderRadius: BorderRadius.circular(10),
            border: Border.all(color: p.border),
          ),
          child: Row(
            mainAxisSize: MainAxisSize.min,
            children: [
              IconButton(
                tooltip: 'Decrease screenshot delay',
                icon: const Icon(Icons.remove_rounded, size: 16),
                visualDensity: controller.isAndroid
                    ? VisualDensity.standard
                    : VisualDensity.compact,
                onPressed: delay <= 0
                    ? null
                    : () => controller.configure({
                        'delay': ((delay * 10).round() - 1) / 10,
                      }),
              ),
              SizedBox(
                width: 40,
                child: Text(
                  '${delay.toStringAsFixed(1)} s',
                  textAlign: TextAlign.center,
                  style: const TextStyle(
                    fontSize: 12,
                    fontWeight: FontWeight.w700,
                    fontFamily: 'monospace',
                  ),
                ),
              ),
              IconButton(
                tooltip: 'Increase screenshot delay',
                icon: const Icon(Icons.add_rounded, size: 16),
                visualDensity: controller.isAndroid
                    ? VisualDensity.standard
                    : VisualDensity.compact,
                onPressed: delay >= 1
                    ? null
                    : () => controller.configure({
                        'delay': ((delay * 10).round() + 1) / 10,
                      }),
              ),
            ],
          ),
        ),
      ],
    );
  }

  Widget _moveStatus() {
    final result = controller.state!['game_result'] as String?;
    final error = controller.error;
    final invalidPosition =
        error != null &&
        (error.contains('Unsupported position') ||
            error.contains('King can be captured') ||
            error.contains('Invalid FEN') ||
            error.contains('Expected one king'));
    final p = ChessPalette.of(context);
    final accent = error != null
        ? p.threat
        : result != null
        ? p.accent
        : coachMode
        ? p.info
        : busy || autoMode
        ? p.maia
        : p.accent;
    final badgeLabel = error != null
        ? 'ATTENTION'
        : result != null
        ? 'FINISHED'
        : coachMode
        ? 'COACH'
        : autoMode
        ? 'AUTO'
        : busy
        ? 'WORKING'
        : 'READY';
    final title = error != null
        ? invalidPosition
              ? 'Check the board position'
              : 'Move could not be completed'
        : switch (result) {
            'checkmate' => 'Checkmate!',
            'stalemate' => 'Draw by stalemate',
            'game_over' => 'Game over',
            _ => controller.state!['status'] as String,
          };
    final move = (controller.state!['analysis'] as Map?)?['best_move'];
    return AnimatedContainer(
      duration: const Duration(milliseconds: 220),
      padding: const EdgeInsets.fromLTRB(0, 0, 12, 10),
      decoration: BoxDecoration(
        color: accent.withValues(alpha: 0.08),
        border: Border.all(color: accent.withValues(alpha: 0.3)),
        borderRadius: BorderRadius.circular(12),
      ),
      clipBehavior: Clip.antiAlias,
      child: IntrinsicHeight(
        child: Row(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Container(width: 3.5, color: accent),
            const SizedBox(width: 10),
            Expanded(
              child: Padding(
                padding: const EdgeInsets.only(top: 10),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  children: [
                    Row(
                      crossAxisAlignment: CrossAxisAlignment.center,
                      children: [
                        LiveStatusDot(
                          color: accent,
                          pulsing: (busy || autoMode || coachMode) && error == null,
                        ),
                        const SizedBox(width: 8),
                        Expanded(
                          child: Text(
                            title,
                            style: TextStyle(
                              fontSize: result != null ? 15.5 : 12.5,
                              color: error != null || result != null
                                  ? accent
                                  : Colors.white,
                              fontWeight: result != null || error != null
                                  ? FontWeight.w700
                                  : FontWeight.w600,
                            ),
                          ),
                        ),
                        if (error == null && result == null && !controller.isAndroid)
                          Container(
                            padding: const EdgeInsets.symmetric(
                              horizontal: 6,
                              vertical: 2,
                            ),
                            decoration: BoxDecoration(
                              color: accent.withValues(alpha: 0.14),
                              borderRadius: BorderRadius.circular(5),
                            ),
                            child: Text(
                              badgeLabel,
                              style: TextStyle(
                                fontSize: 9,
                                fontWeight: FontWeight.w800,
                                letterSpacing: 0.6,
                                color: accent,
                              ),
                            ),
                          ),
                      ],
                    ),
                    if (error != null || result != null) ...[
                      const SizedBox(height: 6),
                      Text(
                        error != null
                            ? invalidPosition
                                  ? 'Make sure the board is fully visible and your selected color is correct, then try Play again.'
                                  : 'Check the board before trying Play again. Your settings are unchanged.'
                            : move != null
                            ? 'Move played: $move'
                            : 'This game has finished.',
                        style: const TextStyle(
                          fontSize: 11.5,
                          color: Colors.white70,
                        ),
                      ),
                      const SizedBox(height: 6),
                      Align(
                        alignment: Alignment.centerRight,
                        child: error != null
                            ? TextButton(
                                onPressed: () => showDialog<void>(
                                  context: context,
                                  builder: (_) => AlertDialog(
                                    title: const Text('Move details'),
                                    scrollable: true,
                                    content: SelectableText(error),
                                    actions: [
                                      TextButton(
                                        onPressed: () =>
                                            Navigator.of(context).pop(),
                                        child: const Text('Close'),
                                      ),
                                    ],
                                  ),
                                ),
                                child: const Text('Details'),
                              )
                            : OutlinedButton(
                                onPressed: newGame,
                                child: const Text('New game'),
                              ),
                      ),
                    ],
                  ],
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }

  List<Widget> _analysisInsights() {
    final s = controller.state!;
    final analysis = s['analysis'] as Map<String, dynamic>?;
    final rawLines = (s['lines'] as List?) ?? const [];
    final lines = rawLines
        .whereType<Map>()
        .map((e) => Map<String, dynamic>.from(e))
        .toList();
    final rawMaia = (s['maia_candidates'] as List?) ?? const [];
    final maiaCandidates = rawMaia
        .whereType<Map>()
        .map((e) => Map<String, dynamic>.from(e))
        .toList();
    final rawHistory = (s['history'] as List?) ?? const [];
    final history = rawHistory
        .whereType<Map>()
        .map((e) => Map<String, dynamic>.from(e))
        .toList();
    final opening = s['opening'] is Map
        ? Map<String, dynamic>.from(s['opening'] as Map)
        : null;
    final accuracy = s['accuracy'] is Map
        ? Map<String, dynamic>.from(s['accuracy'] as Map)
        : null;
    final score = analysis?['score'] is Map
        ? Map<String, dynamic>.from(analysis!['score'] as Map)
        : null;
    final wdl = lines.isNotEmpty && lines.first['wdl'] is List
        ? (lines.first['wdl'] as List)
              .map((v) => (v as num).toInt())
              .toList()
        : null;
    final fen = s['confirmed_fen'] as String?;
    final showBoard = s['show_mini_board'] != false && fen != null;
    final arrows = <BoardArrow>[
      if (lines.isNotEmpty && lines.first['move'] is String)
        BoardArrow(
          uci: lines.first['move'] as String,
          color: const Color(0xff4caf50),
          opacity: 0.9,
        )
      else if (analysis?['best_move'] is String)
        BoardArrow(
          uci: analysis!['best_move'] as String,
          color: const Color(0xff4caf50),
          opacity: 0.9,
        ),
      if (lines.length > 1 && lines[1]['move'] is String)
        BoardArrow(
          uci: lines[1]['move'] as String,
          color: const Color(0xff42a5f5),
          opacity: 0.65,
        ),
      if (maiaCandidates.isNotEmpty && maiaCandidates.first['move'] is String)
        BoardArrow(
          uci: maiaCandidates.first['move'] as String,
          color: const Color(0xffffb74d),
          opacity: 0.75,
        ),
      if (s['threat_move'] is String)
        BoardArrow(
          uci: s['threat_move'] as String,
          color: const Color(0xffef5350),
          opacity: 0.85,
        ),
      if (selectedHintMove != null)
        BoardArrow(
          uci: selectedHintMove!,
          color: const Color(0xffab47bc),
          opacity: 0.95,
        ),
    ];
    final lastMove = history.isNotEmpty
        ? history.last['move'] as String?
        : analysis?['best_move'] as String?;
    final widgets = <Widget>[];
    if (score != null) {
      widgets.add(const SizedBox(height: 10));
      widgets.add(EvalBar(score: score, wdl: wdl));
    }
    if (showBoard) {
      widgets.add(const SizedBox(height: 10));
      widgets.add(
        MiniBoard(
          fen: fen,
          flipped: color == 'Black',
          lastMove: lastMove,
          arrows: arrows,
          size: controller.isAndroid ? 176 : 188,
        ),
      );
    }
    if (lines.isNotEmpty || maiaCandidates.isNotEmpty) {
      widgets.add(const SizedBox(height: 10));
      widgets.add(
        CandidateLines(
          lines: lines,
          maiaCandidates: maiaCandidates,
          selectedMove: selectedHintMove,
          onSelectMove: (mv) => setState(
            () => selectedHintMove = selectedHintMove == mv ? null : mv,
          ),
        ),
      );
    }
    final motifs = ((s['motifs'] as List?) ?? const [])
        .map((e) => e.toString())
        .toList();
    final coachNote = s['coach_note'] as String?;
    final threatMove = s['threat_move'] as String?;
    if (threatMove != null) {
      widgets.add(const SizedBox(height: 8));
      widgets.add(
        Container(
          padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
          decoration: BoxDecoration(
            color: ChessPalette.of(context).threat.withValues(alpha: 0.12),
            borderRadius: BorderRadius.circular(8),
            border: Border.all(
              color: ChessPalette.of(context).threat.withValues(alpha: 0.4),
            ),
          ),
          child: Row(
            children: [
              Icon(
                Icons.warning_amber_rounded,
                size: 15,
                color: ChessPalette.of(context).threat,
              ),
              const SizedBox(width: 6),
              Expanded(
                child: Text(
                  'Opponent threat radar: $threatMove',
                  style: TextStyle(
                    fontSize: 11,
                    fontWeight: FontWeight.w700,
                    fontFamily: 'monospace',
                    color: ChessPalette.of(context).threat,
                  ),
                ),
              ),
            ],
          ),
        ),
      );
    }
    if (motifs.isNotEmpty) {
      widgets.add(const SizedBox(height: 7));
      widgets.add(
        Wrap(
          spacing: 6,
          runSpacing: 4,
          children: [
            for (final tag in motifs)
              Chip(
                avatar: Icon(
                  Icons.bolt_rounded,
                  size: 12,
                  color: ChessPalette.of(context).maia,
                ),
                label: Text(tag, style: const TextStyle(fontSize: 10)),
                visualDensity: VisualDensity.compact,
                padding: EdgeInsets.zero,
              ),
          ],
        ),
      );
    }
    if (coachNote != null && coachNote.isNotEmpty) {
      widgets.add(const SizedBox(height: 7));
      widgets.add(
        Container(
          padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 8),
          decoration: BoxDecoration(
            color: ChessPalette.of(context).info.withValues(alpha: 0.08),
            borderRadius: BorderRadius.circular(9),
            border: Border.all(
              color: ChessPalette.of(context).info.withValues(alpha: 0.25),
            ),
          ),
          child: Row(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Icon(
                Icons.lightbulb_outline_rounded,
                size: 14,
                color: ChessPalette.of(context).info,
              ),
              const SizedBox(width: 7),
              Expanded(
                child: Text(
                  coachNote,
                  style: const TextStyle(
                    fontSize: 11.5,
                    height: 1.32,
                    color: Colors.white70,
                  ),
                ),
              ),
            ],
          ),
        ),
      );
    }
    if (history.length >= 2) {
      widgets.add(const SizedBox(height: 10));
      widgets.add(
        EvalChart(
          history: history,
          selectedPly: selectedPly,
          onSelectPly: (ply) => setState(() => selectedPly = ply),
        ),
      );
    }
    if (history.isNotEmpty || opening != null) {
      widgets.add(const SizedBox(height: 10));
      widgets.add(
        GameHistoryPanel(
          history: history,
          opening: opening,
          accuracy: accuracy,
          onExportPgn: controller.exportPgn,
        ),
      );
      if (history.any(
        (m) => m['class'] == 'blunder' || m['class'] == 'mistake',
      )) {
        widgets.add(
          Align(
            alignment: Alignment.centerRight,
            child: TextButton.icon(
              onPressed: () => showDialog<void>(
                context: context,
                builder: (_) => MistakeReplayDialog(
                  history: history,
                  bestMoveHint: analysis?['best_move'] as String?,
                ),
              ),
              icon: const Icon(Icons.replay, size: 16),
              label: const Text('Review mistakes'),
            ),
          ),
        );
      }
    }
    return widgets;
  }

  Widget _colorCard({
    required String label,
    required String hint,
    required String keycap,
    required String tooltip,
    required Widget badge,
    required VoidCallback onPressed,
  }) {
    final p = ChessPalette.of(context);
    return Expanded(
      child: Tooltip(
        message: tooltip,
        child: Material(
          color: p.surfaceElevated,
          borderRadius: BorderRadius.circular(9),
          child: InkWell(
            onTap: onPressed,
            borderRadius: BorderRadius.circular(9),
            hoverColor: p.accentSoft,
            child: Container(
              padding: const EdgeInsets.symmetric(vertical: 11, horizontal: 6),
              decoration: BoxDecoration(
                borderRadius: BorderRadius.circular(9),
                border: Border.all(color: p.border, width: 1),
              ),
              child: Column(
                mainAxisSize: MainAxisSize.min,
                children: [
                  badge,
                  const SizedBox(height: 6),
                  FittedBox(
                    child: Text(
                      label,
                      style: const TextStyle(
                        fontSize: 13,
                        fontWeight: FontWeight.w800,
                        color: Colors.white,
                      ),
                    ),
                  ),
                  const SizedBox(height: 2),
                  Row(
                    mainAxisAlignment: MainAxisAlignment.center,
                    children: [
                      Flexible(
                        child: Text(
                          hint,
                          overflow: TextOverflow.ellipsis,
                          style: const TextStyle(
                            fontSize: 9.5,
                            color: Colors.white54,
                          ),
                        ),
                      ),
                      if (!controller.isAndroid) ...[
                        const SizedBox(width: 4),
                        KbdBadge(keycap),
                      ],
                    ],
                  ),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }

  Widget _modeToggleCard({
    required IconData icon,
    required String title,
    required String subtitle,
    required bool active,
    required Color activeColor,
    required VoidCallback? onTap,
  }) {
    final p = ChessPalette.of(context);
    return AnimatedContainer(
      duration: const Duration(milliseconds: 160),
      decoration: BoxDecoration(
        color: active ? activeColor.withValues(alpha: 0.14) : p.canvas,
        borderRadius: BorderRadius.circular(9),
        border: Border.all(
          color: active ? activeColor.withValues(alpha: 0.6) : p.border,
          width: 1,
        ),
      ),
      child: InkWell(
        borderRadius: BorderRadius.circular(11),
        onTap: onTap,
        child: Padding(
          padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 8),
          child: Row(
            children: [
              Container(
                width: 28,
                height: 28,
                decoration: BoxDecoration(
                  color: active
                      ? activeColor.withValues(alpha: 0.22)
                      : p.surfaceElevated,
                  borderRadius: BorderRadius.circular(8),
                ),
                child: Icon(
                  icon,
                  size: 16,
                  color: active ? activeColor : Colors.white54,
                ),
              ),
              const SizedBox(width: 9),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      title,
                      style: TextStyle(
                        fontSize: 12.5,
                        fontWeight: FontWeight.w700,
                        color: onTap == null ? Colors.white38 : Colors.white,
                      ),
                    ),
                    Text(
                      subtitle,
                      style: const TextStyle(
                        fontSize: 10,
                        color: Colors.white54,
                      ),
                    ),
                  ],
                ),
              ),
              Switch.adaptive(
                value: active,
                activeTrackColor: activeColor,
                onChanged: onTap == null ? null : (_) => onTap(),
              ),
            ],
          ),
        ),
      ),
    );
  }

  Widget _quickToolsStrip() {
    final p = ChessPalette.of(context);
    Widget chip(IconData icon, String label, VoidCallback onTap) => Expanded(
      child: OutlinedButton.icon(
        style: OutlinedButton.styleFrom(
          minimumSize: const Size(0, 32),
          padding: const EdgeInsets.symmetric(horizontal: 6),
          textStyle: const TextStyle(fontSize: 11, fontWeight: FontWeight.w600),
          backgroundColor: p.canvas.withValues(alpha: 0.45),
        ),
        onPressed: onTap,
        icon: Icon(icon, size: 14, color: p.accent),
        label: FittedBox(child: Text(label)),
      ),
    );
    return Row(
      children: [
        chip(
          Icons.bar_chart_rounded,
          'Stats',
          () => showDialog<void>(
            context: context,
            builder: (_) => ArchiveDashboardDialog(controller: controller),
          ),
        ),
        const SizedBox(width: 6),
        chip(
          Icons.grid_on_rounded,
          'FEN Lab',
          () => showDialog<void>(
            context: context,
            builder: (_) => SparringBoardDialog(controller: controller),
          ),
        ),
        const SizedBox(width: 6),
        chip(
          Icons.keyboard_rounded,
          'Hotkeys',
          () => showDialog<void>(
            context: context,
            builder: (_) => HotkeyRecorderDialog(controller: controller),
          ),
        ),
      ],
    );
  }

  Widget _controls() => GlassPanel(
    borderRadius: 16,
    blur: 16,
    opacity: 0.55,
    padding: const EdgeInsets.all(15),
    child: Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
          if (color == null) ...[
            const Text(
              'Select Your Color:',
              textAlign: TextAlign.center,
              style: TextStyle(fontSize: 15, fontWeight: FontWeight.w700),
            ),
            const SizedBox(height: 12),
            Row(
              children: [
                _colorCard(
                  label: 'Auto',
                  hint: 'Detect',
                  keycap: 'F',
                  tooltip:
                      'Find your color from the board when you press Play (F)',
                  badge: Container(
                    width: 40,
                    height: 40,
                    alignment: Alignment.center,
                    decoration: BoxDecoration(
                      gradient: LinearGradient(
                        begin: Alignment.topLeft,
                        end: Alignment.bottomRight,
                        colors: [
                          ChessPalette.of(context).accent.withValues(alpha: 0.28),
                          ChessPalette.of(context).info.withValues(alpha: 0.16),
                        ],
                      ),
                      shape: BoxShape.circle,
                      border: Border.all(
                        color: ChessPalette.of(context).accent.withValues(
                          alpha: 0.5,
                        ),
                      ),
                    ),
                    child: Icon(
                      Icons.auto_awesome_rounded,
                      size: 20,
                      color: ChessPalette.of(context).accent,
                    ),
                  ),
                  onPressed: () => selectColor('Auto'),
                ),
                const SizedBox(width: 8),
                _colorCard(
                  label: 'White',
                  hint: '1st',
                  keycap: 'W',
                  tooltip: 'Play as White (W)',
                  badge: Container(
                    width: 40,
                    height: 40,
                    alignment: Alignment.center,
                    decoration: BoxDecoration(
                      gradient: const LinearGradient(
                        begin: Alignment.topLeft,
                        end: Alignment.bottomRight,
                        colors: [Color(0xfffafafa), Color(0xffd4d8dd)],
                      ),
                      shape: BoxShape.circle,
                      boxShadow: [
                        BoxShadow(
                          color: Colors.white.withValues(alpha: 0.18),
                          blurRadius: 8,
                        ),
                      ],
                    ),
                    child: const Text(
                      '♔',
                      style: TextStyle(
                        fontSize: 23,
                        height: 1,
                        color: Color(0xff14171a),
                      ),
                    ),
                  ),
                  onPressed: () => selectColor('White'),
                ),
                const SizedBox(width: 8),
                _colorCard(
                  label: 'Black',
                  hint: '2nd',
                  keycap: 'B',
                  tooltip: 'Play as Black (B)',
                  badge: Container(
                    width: 40,
                    height: 40,
                    alignment: Alignment.center,
                    decoration: BoxDecoration(
                      gradient: const LinearGradient(
                        begin: Alignment.topLeft,
                        end: Alignment.bottomRight,
                        colors: [Color(0xff2c333b), Color(0xff101317)],
                      ),
                      shape: BoxShape.circle,
                      border: Border.all(
                        color: Colors.white.withValues(alpha: 0.22),
                      ),
                    ),
                    child: const Text(
                      '♚',
                      style: TextStyle(
                        fontSize: 23,
                        height: 1,
                        color: Color(0xffe5e7eb),
                      ),
                    ),
                  ),
                  onPressed: () => selectColor('Black'),
                ),
              ],
            ),
            const SizedBox(height: 16),
            _engineControl(),
            const SizedBox(height: 14),
            _delayControl(),
            const SizedBox(height: 14),
            const Text(
              'Move Mode',
              style: TextStyle(fontSize: 13, fontWeight: FontWeight.w600),
            ),
            const SizedBox(height: 8),
            SegmentedButton<String>(
              style: SegmentedButton.styleFrom(
                minimumSize: const Size(0, 38),
              ),
              showSelectedIcon: false,
              segments: const [
                ButtonSegment(
                  value: 'drag',
                  icon: Icon(Icons.pan_tool_alt_outlined, size: 15),
                  label: Text('Drag'),
                ),
                ButtonSegment(
                  value: 'click',
                  icon: Icon(Icons.touch_app_outlined, size: 15),
                  label: Text('Click'),
                ),
              ],
              selected: {mode},
              onSelectionChanged: (value) =>
                  controller.configure({'mode': value.single}),
            ),
            if (!controller.isAndroid) ...[
              const SizedBox(height: 12),
              _quickToolsStrip(),
            ],
          ] else ...[
            Row(
              children: [
                Expanded(
                  child: DecoratedBox(
                    decoration: BoxDecoration(
                      borderRadius: BorderRadius.circular(11),
                      boxShadow: canPlay
                          ? [
                              BoxShadow(
                                color: ChessPalette.of(context).accent
                                    .withValues(alpha: 0.28),
                                blurRadius: 12,
                                offset: const Offset(0, 3),
                              ),
                            ]
                          : null,
                    ),
                    child: FilledButton(
                      key: playKey,
                      style: FilledButton.styleFrom(
                        minimumSize: Size(0, controller.isAndroid ? 48 : 46),
                      ),
                      onPressed: !canPlay
                          ? null
                          : controller.isAndroid
                          ? () => controller.platformAction('showControls')
                          : play,
                      child: Row(
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          Icon(
                            controller.isAndroid
                                ? Icons.bubble_chart_outlined
                                : Icons.bolt_rounded,
                            size: 19,
                          ),
                          const SizedBox(width: 6),
                          Flexible(
                            child: Text(
                              controller.isAndroid
                                  ? 'Show floating controls'
                                  : 'Play Next Move',
                              overflow: TextOverflow.ellipsis,
                            ),
                          ),
                        ],
                      ),
                    ),
                  ),
                ),
                const SizedBox(width: 8),
                OutlinedButton(
                  style: OutlinedButton.styleFrom(
                    minimumSize: Size(68, controller.isAndroid ? 48 : 46),
                    foregroundColor: busy || autoMode
                        ? ChessPalette.of(context).threat
                        : Colors.white54,
                    side: BorderSide(
                      color: busy || autoMode
                          ? ChessPalette.of(context).threat.withValues(
                              alpha: 0.55,
                            )
                          : ChessPalette.of(context).border,
                    ),
                  ),
                  onPressed: busy || autoMode
                      ? () => controller.command('stop')
                      : null,
                  child: const Text('Stop'),
                ),
              ],
            ),
            const SizedBox(height: 14),
            const Text(
              'Castling Rights',
              style: TextStyle(
                fontSize: 12,
                fontWeight: FontWeight.w700,
                color: Colors.white60,
              ),
            ),
            const SizedBox(height: 2),
            Row(
              children: [
                Expanded(
                  child: _checkbox(
                    'Kingside',
                    kingside,
                    (value) => controller.configure({'kingside': value}),
                  ),
                ),
                const SizedBox(width: 8),
                Expanded(
                  child: _checkbox(
                    'Queenside',
                    queenside,
                    (value) => controller.configure({'queenside': value}),
                  ),
                ),
              ],
            ),
            if (!controller.isAndroid) ...[
              const SizedBox(height: 6),
              Tooltip(
                message:
                    'Start on your turn. Auto plays the first move, then waits for the opponent.',
                child: _modeToggleCard(
                  icon: Icons.autorenew_rounded,
                  title: 'Auto Next Moves',
                  subtitle: 'Replies automatically on your turn (A)',
                  active: autoMode,
                  activeColor: ChessPalette.of(context).accent,
                  onTap: autoMode || canStartAuto
                      ? () => setAuto(!autoMode)
                      : null,
                ),
              ),
              const SizedBox(height: 6),
              _modeToggleCard(
                icon: Icons.visibility_outlined,
                title: 'Coach (Hint Arrows)',
                subtitle: 'Shows live hint arrows, never clicks (H)',
                active: coachMode,
                activeColor: ChessPalette.of(context).info,
                onTap: coachMode || canStartCoach
                    ? () => controller.setCoach(!coachMode)
                    : null,
              ),
            ],
            const SizedBox(height: 10),
            _moveStatus(),
            ..._analysisInsights(),
            const SizedBox(height: 12),
            _engineControl(),
            if (!controller.isAndroid) ...[
              const SizedBox(height: 10),
              _quickToolsStrip(),
            ],
          ],
        ],
      ),
    );

  @override
  Widget build(BuildContext context) => controller.state == null
      ? Scaffold(
          body: GlassBackdrop(
            child: Center(
              child: Text(controller.error ?? 'Starting ChessMaster...'),
            ),
          ),
        )
      : CallbackShortcuts(
          bindings: controller.isAndroid
              ? {}
              : {
                  const SingleActivator(LogicalKeyboardKey.escape): changeColor,
                  const SingleActivator(LogicalKeyboardKey.keyF): () {
                    if (color == null) selectColor('Auto');
                  },
                  const SingleActivator(LogicalKeyboardKey.keyW): () {
                    if (color == null) selectColor('White');
                  },
                  const SingleActivator(LogicalKeyboardKey.keyB): () {
                    if (color == null) selectColor('Black');
                  },
                  const SingleActivator(LogicalKeyboardKey.arrowRight): () =>
                      controller.configure(
                        maia
                            ? {'rating': (rating + 100).clamp(1000, 2000)}
                            : {'depth': (depth + 1).clamp(10, 30)},
                      ),
                  const SingleActivator(LogicalKeyboardKey.arrowLeft): () =>
                      controller.configure(
                        maia
                            ? {'rating': (rating - 100).clamp(1000, 2000)}
                            : {'depth': (depth - 1).clamp(10, 30)},
                      ),
                  const SingleActivator(LogicalKeyboardKey.keyP): () {
                    play();
                  },
                  const SingleActivator(LogicalKeyboardKey.keyA): toggleAuto,
                  const SingleActivator(LogicalKeyboardKey.keyH): () {
                    if (color != null) toggleCoach();
                  },
                  const SingleActivator(LogicalKeyboardKey.keyD): () {
                    if (color == null) controller.configure({'mode': 'drag'});
                  },
                  const SingleActivator(LogicalKeyboardKey.keyC): () {
                    if (color == null) controller.configure({'mode': 'click'});
                  },
                  const SingleActivator(LogicalKeyboardKey.arrowUp): () {
                    if (color == null) {
                      controller.configure({
                        'delay': ((delay * 10).round() + 1).clamp(0, 10) / 10,
                      });
                    }
                  },
                  const SingleActivator(LogicalKeyboardKey.arrowDown): () {
                    if (color == null) {
                      controller.configure({
                        'delay': ((delay * 10).round() - 1).clamp(0, 10) / 10,
                      });
                    }
                  },
                  const SingleActivator(LogicalKeyboardKey.keyK): () {
                    if (color != null) {
                      controller.configure({'kingside': !kingside});
                    }
                  },
                  const SingleActivator(LogicalKeyboardKey.keyQ): () {
                    if (color != null) {
                      controller.configure({'queenside': !queenside});
                    }
                  },
                },
          child: Focus(
            autofocus: true,
            child: Scaffold(
              backgroundColor: _compactSetup
                  ? ChessPalette.of(context).surface
                  : null,
              appBar: controller.isAndroid
                  ? AppBar(
                      automaticallyImplyLeading: false,
                      title: _header(),
                      titleSpacing: 15,
                      toolbarHeight: 60,
                      backgroundColor: ChessPalette.of(context).canvas,
                      scrolledUnderElevation: 0,
                    )
                  : null,
              body: GlassBackdrop(
                child: SafeArea(
                  child: ListView(
                    padding: _compactSetup
                        ? EdgeInsets.zero
                        : const EdgeInsets.symmetric(
                            horizontal: 15,
                            vertical: 12,
                          ),
                    children: [
                      if (!_compactSetup && !controller.isAndroid) ...[
                        _header(),
                        const SizedBox(height: 12),
                      ],
                      if (update case final info?
                          when !updateDismissed && !_compactSetup) ...[
                        _updateNotice(info),
                        const SizedBox(height: 12),
                      ],
                      if (_showSetup) ...[_setup(), const SizedBox(height: 12)],
                      if (!_showSetup ||
                          controller.state!['engine_ready'] == true &&
                              !busy) ...[
                        if (controller.isAndroid) ...[
                          _phoneSetup(),
                          const SizedBox(height: 12),
                        ],
                        if (hudMode && !controller.isAndroid)
                          HudStrip(
                            evalText: () {
                              final score =
                                  (controller.state!['analysis']
                                          as Map?)?['score']
                                      as Map?;
                              if (score == null) return '0.0';
                              if (score['kind'] == 'mate') {
                                return 'M${score['value']}';
                              }
                              final p = ((score['value'] as num?) ?? 0) / 100.0;
                              return '${p >= 0 ? '+' : ''}${p.toStringAsFixed(1)}';
                            }(),
                            bestMove:
                                (controller.state!['analysis']
                                        as Map?)?['best_move']
                                    as String?,
                            maiaMove: () {
                              final m =
                                  (controller.state!['maia_candidates']
                                      as List?) ??
                                  const [];
                              return m.isNotEmpty
                                  ? (m.first as Map)['move'] as String?
                                  : null;
                            }(),
                            threatMove:
                                controller.state!['threat_move'] as String?,
                            coachMode: coachMode,
                            busy: busy,
                            onPlay: play,
                            onToggleCoach: toggleCoach,
                            onStop: () => controller.command('stop'),
                            onExpand: () => setState(() => hudMode = false),
                          )
                        else
                          _controls(),
                      ],
                    ],
                  ),
                ),
              ),
            ),
          ),
        );
}
