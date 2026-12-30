import 'package:flutter/material.dart';
import '../pilot_controller.dart';
import 'archive_dashboard.dart';
import 'hotkey_recorder.dart';
import 'sparring_board.dart';

/// Advanced desktop settings: monitor picker, overlay arrows, Multi-PV,
/// adaptive depth, threat radar, voice coach, Syzygy, cloud eval, and tools.
class AdvancedSettingsDialog extends StatefulWidget {
  final PilotController controller;
  const AdvancedSettingsDialog({super.key, required this.controller});

  @override
  State<AdvancedSettingsDialog> createState() => _AdvancedSettingsDialogState();
}

class _AdvancedSettingsDialogState extends State<AdvancedSettingsDialog> {
  List<Map<String, dynamic>> monitors = const [];
  bool loadingMonitors = false;
  late final TextEditingController syzygyCtrl = TextEditingController(
    text: (widget.controller.state?['syzygy_path'] as String?) ?? '',
  );
  String? syzygyStatus;

  @override
  void initState() {
    super.initState();
    _loadMonitors();
  }

  @override
  void dispose() {
    syzygyCtrl.dispose();
    super.dispose();
  }

  Future<void> _loadMonitors() async {
    setState(() => loadingMonitors = true);
    try {
      final list = await widget.controller.listMonitors();
      if (mounted) setState(() => monitors = list);
    } catch (_) {
      // Non-Windows platforms keep default single-monitor behavior.
    } finally {
      if (mounted) setState(() => loadingMonitors = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final s = widget.controller.state ?? const {};
    final monitorIndex = s['monitor_index'] as int?;
    final overlayEnabled = s['overlay_enabled'] == true;
    final adaptiveDepth = s['adaptive_depth'] == true;
    final multipv = (s['multipv'] as num?)?.toInt() ?? 1;
    final blunderCp = (s['blunder_threshold'] as num?)?.toInt() ?? 300;
    final showMiniBoard = s['show_mini_board'] != false;
    final threatRadar = s['threat_radar'] == true;
    final voiceCoach = s['voice_coach'] == true;
    final cloudEval = s['cloud_eval'] == true;
    final clipboardWatch = s['clipboard_watch'] == true;
    final captureBackend = (s['capture_backend'] as String?) ?? 'gdi';

    return AlertDialog(
      title: const Text('Advanced settings'),
      scrollable: true,
      content: SizedBox(
        width: 330,
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            if (!widget.controller.isAndroid && monitors.isNotEmpty) ...[
              const Text(
                'Capture monitor',
                style: TextStyle(fontSize: 13, fontWeight: FontWeight.w600),
              ),
              const SizedBox(height: 6),
              DropdownButtonFormField<int?>(
                initialValue: monitorIndex,
                isExpanded: true,
                decoration: const InputDecoration(
                  isDense: true,
                  border: OutlineInputBorder(),
                ),
                items: [
                  const DropdownMenuItem<int?>(
                    value: null,
                    child: Text('Primary monitor (default)'),
                  ),
                  for (final m in monitors)
                    DropdownMenuItem<int?>(
                      value: m['index'] as int,
                      child: Text(
                        '${m['index']}: ${m['width']}×${m['height']}${m['primary'] == true ? ' (Primary)' : ''}',
                        overflow: TextOverflow.ellipsis,
                      ),
                    ),
                ],
                onChanged: (value) =>
                    widget.controller.configure({'monitor_index': value}),
              ),
              const SizedBox(height: 10),
            ] else if (loadingMonitors) ...[
              const LinearProgressIndicator(),
              const SizedBox(height: 10),
            ],
            const Text(
              'Capture backend',
              style: TextStyle(fontSize: 12, color: Colors.white70),
            ),
            const SizedBox(height: 4),
            DropdownButtonFormField<String>(
              initialValue: captureBackend,
              isExpanded: true,
              decoration: const InputDecoration(
                isDense: true,
                border: OutlineInputBorder(),
              ),
              items: const [
                DropdownMenuItem(value: 'gdi', child: Text('GDI (stable default)')),
                DropdownMenuItem(value: 'dxgi', child: Text('DXGI Auto (fallback GDI)')),
                DropdownMenuItem(value: 'wgc', child: Text('Window Capture (fallback GDI)')),
              ],
              onChanged: (v) {
                if (v != null) {
                  widget.controller.configure({'capture_backend': v});
                }
              },
            ),
            const SizedBox(height: 8),
            SwitchListTile(
              contentPadding: EdgeInsets.zero,
              dense: true,
              title: const Text('Board arrow overlay (Windows)'),
              subtitle: const Text(
                'Draws click-through arrows excluded from screen capture',
                style: TextStyle(fontSize: 11),
              ),
              value: overlayEnabled,
              onChanged: (value) =>
                  widget.controller.configure({'overlay_enabled': value}),
            ),
            SwitchListTile(
              contentPadding: EdgeInsets.zero,
              dense: true,
              title: const Text('Opponent threat radar'),
              subtitle: const Text(
                'Shows red warning arrow for opponent free-move threats',
                style: TextStyle(fontSize: 11),
              ),
              value: threatRadar,
              onChanged: (value) =>
                  widget.controller.configure({'threat_radar': value}),
            ),
            SwitchListTile(
              contentPadding: EdgeInsets.zero,
              dense: true,
              title: const Text('Adaptive smart depth'),
              subtitle: const Text(
                'Faster on forced/low-time moves, deeper in sharp positions',
                style: TextStyle(fontSize: 11),
              ),
              value: adaptiveDepth,
              onChanged: (value) =>
                  widget.controller.configure({'adaptive_depth': value}),
            ),
            SwitchListTile(
              contentPadding: EdgeInsets.zero,
              dense: true,
              title: const Text('Offline voice coach (SAPI)'),
              value: voiceCoach,
              onChanged: (value) =>
                  widget.controller.configure({'voice_coach': value}),
            ),
            SwitchListTile(
              contentPadding: EdgeInsets.zero,
              dense: true,
              title: const Text('Show live mini-board'),
              value: showMiniBoard,
              onChanged: (value) =>
                  widget.controller.configure({'show_mini_board': value}),
            ),
            SwitchListTile(
              contentPadding: EdgeInsets.zero,
              dense: true,
              title: const Text('Clipboard FEN/PGN watcher'),
              value: clipboardWatch,
              onChanged: (value) =>
                  widget.controller.configure({'clipboard_watch': value}),
            ),
            SwitchListTile(
              contentPadding: EdgeInsets.zero,
              dense: true,
              title: const Text('Lichess Cloud Eval (optional online)'),
              value: cloudEval,
              onChanged: (value) =>
                  widget.controller.configure({'cloud_eval': value}),
            ),
            const Divider(height: 16),
            Text(
              'Analysis lines (Multi-PV): $multipv',
              style: const TextStyle(fontSize: 13),
            ),
            Slider(
              min: 1,
              max: 3,
              divisions: 2,
              value: multipv.toDouble(),
              onChanged: (v) =>
                  widget.controller.configure({'multipv': v.round()}),
            ),
            Text(
              'Maia blunder guard: $blunderCp cp',
              style: const TextStyle(fontSize: 13),
            ),
            Slider(
              min: 100,
              max: 600,
              divisions: 10,
              value: blunderCp.clamp(100, 600).toDouble(),
              onChanged: (v) =>
                  widget.controller.configure({'blunder_threshold': v.round()}),
            ),
            const Divider(height: 16),
            TextField(
              controller: syzygyCtrl,
              decoration: const InputDecoration(
                labelText: 'Syzygy Tablebase Folder',
                isDense: true,
                border: OutlineInputBorder(),
              ),
              onSubmitted: (v) =>
                  widget.controller.configure({'syzygy_path': v.trim()}),
            ),
            Row(
              children: [
                TextButton(
                  onPressed: () async {
                    final path = syzygyCtrl.text.trim();
                    widget.controller.configure({'syzygy_path': path});
                    if (path.isEmpty) {
                      setState(() => syzygyStatus = 'Cleared');
                      return;
                    }
                    try {
                      final info = await widget.controller.inspectSyzygy(path);
                      if (mounted) {
                        setState(
                          () => syzygyStatus =
                              '${info['rtbw_files']} WDL · ${info['rtbz_files']} DTZ (up to ${info['max_pieces']}-piece)',
                        );
                      }
                    } catch (e) {
                      if (mounted) setState(() => syzygyStatus = '$e');
                    }
                  },
                  child: const Text('Check folder'),
                ),
                if (syzygyStatus != null)
                  Expanded(
                    child: Text(
                      syzygyStatus!,
                      overflow: TextOverflow.ellipsis,
                      style: const TextStyle(fontSize: 11, color: Colors.white70),
                    ),
                  ),
              ],
            ),
            const Divider(height: 16),
            Wrap(
              spacing: 8,
              runSpacing: 6,
              children: [
                OutlinedButton.icon(
                  onPressed: () => showDialog<void>(
                    context: context,
                    builder: (_) =>
                        HotkeyRecorderDialog(controller: widget.controller),
                  ),
                  icon: const Icon(Icons.keyboard, size: 16),
                  label: const Text('Hotkeys'),
                ),
                OutlinedButton.icon(
                  onPressed: () => showDialog<void>(
                    context: context,
                    builder: (_) =>
                        ArchiveDashboardDialog(controller: widget.controller),
                  ),
                  icon: const Icon(Icons.bar_chart, size: 16),
                  label: const Text('Stats'),
                ),
                OutlinedButton.icon(
                  onPressed: () => showDialog<void>(
                    context: context,
                    builder: (_) =>
                        SparringBoardDialog(controller: widget.controller),
                  ),
                  icon: const Icon(Icons.grid_on, size: 16),
                  label: const Text('FEN Lab'),
                ),
              ],
            ),
          ],
        ),
      ),
      actions: [
        TextButton(
          onPressed: () {
            widget.controller.savePrefs();
            Navigator.of(context).pop();
          },
          child: const Text('Save & Close'),
        ),
      ],
    );
  }
}
