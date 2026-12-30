import 'package:flutter/material.dart';
import '../pilot_controller.dart';

/// Custom global hotkey editor dialog (supports combos like Ctrl+Shift+X, Alt+Shift+P).
class HotkeyRecorderDialog extends StatefulWidget {
  final PilotController controller;
  const HotkeyRecorderDialog({super.key, required this.controller});

  @override
  State<HotkeyRecorderDialog> createState() => _HotkeyRecorderDialogState();
}

class _HotkeyRecorderDialogState extends State<HotkeyRecorderDialog> {
  late final TextEditingController playCtrl;
  late final TextEditingController autoCtrl;
  late final TextEditingController stopCtrl;
  String? status;

  @override
  void initState() {
    super.initState();
    final existing =
        ((widget.controller.state?['custom_hotkeys'] as List?) ??
                ['Alt+Shift+P', 'Alt+Shift+A', 'Alt+Shift+S'])
            .map((e) => e.toString())
            .toList();
    playCtrl = TextEditingController(
      text: existing.isNotEmpty ? existing[0] : 'Alt+Shift+P',
    );
    autoCtrl = TextEditingController(
      text: existing.length > 1 ? existing[1] : 'Alt+Shift+A',
    );
    stopCtrl = TextEditingController(
      text: existing.length > 2 ? existing[2] : 'Alt+Shift+S',
    );
  }

  @override
  void dispose() {
    playCtrl.dispose();
    autoCtrl.dispose();
    stopCtrl.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => AlertDialog(
    title: const Text('Custom Global Hotkeys'),
    content: SizedBox(
      width: 300,
      child: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          TextField(
            controller: playCtrl,
            decoration: const InputDecoration(
              labelText: 'Play Next Move',
              hintText: 'Alt+Shift+P',
              border: OutlineInputBorder(),
              isDense: true,
            ),
          ),
          const SizedBox(height: 10),
          TextField(
            controller: autoCtrl,
            decoration: const InputDecoration(
              labelText: 'Toggle Auto',
              hintText: 'Alt+Shift+A',
              border: OutlineInputBorder(),
              isDense: true,
            ),
          ),
          const SizedBox(height: 10),
          TextField(
            controller: stopCtrl,
            decoration: const InputDecoration(
              labelText: 'Stop',
              hintText: 'Alt+Shift+S',
              border: OutlineInputBorder(),
              isDense: true,
            ),
          ),
          if (status != null) ...[
            const SizedBox(height: 8),
            Text(
              status!,
              style: const TextStyle(fontSize: 12, color: Color(0xff81c784)),
            ),
          ],
        ],
      ),
    ),
    actions: [
      TextButton(
        onPressed: () => Navigator.of(context).pop(),
        child: const Text('Close'),
      ),
      FilledButton(
        onPressed: () async {
          try {
            await widget.controller.setCustomHotkeys([
              playCtrl.text.trim(),
              autoCtrl.text.trim(),
              stopCtrl.text.trim(),
            ]);
            if (mounted) {
              setState(
                () => status =
                    'Saved! Restart ChessPilot to register new global keys.',
              );
            }
          } catch (e) {
            if (mounted) setState(() => status = '$e');
          }
        },
        child: const Text('Save'),
      ),
    ],
  );
}
