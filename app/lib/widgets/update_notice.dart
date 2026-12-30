import 'package:flutter/material.dart';
import 'theme.dart';

class UpdateNoticeBanner extends StatelessWidget {
  final VoidCallback onUpdate;
  final VoidCallback onDismiss;
  const UpdateNoticeBanner({
    super.key,
    required this.onUpdate,
    required this.onDismiss,
  });

  @override
  Widget build(BuildContext context) {
    final p = ChessPalette.of(context);
    return Container(
      padding: const EdgeInsets.fromLTRB(12, 8, 6, 8),
      decoration: BoxDecoration(
        gradient: LinearGradient(
          colors: [p.accentSoft, p.surface],
        ),
        border: Border.all(color: p.accent.withValues(alpha: 0.4)),
        borderRadius: BorderRadius.circular(12),
      ),
      child: Row(
        children: [
          Icon(Icons.auto_awesome, size: 16, color: p.accent),
          const SizedBox(width: 8),
          const Expanded(
            child: Text(
              'A new version of ChessPilot is ready.',
              style: TextStyle(fontSize: 12.5, fontWeight: FontWeight.w500),
            ),
          ),
          TextButton(
            style: TextButton.styleFrom(
              foregroundColor: p.accent,
              textStyle: const TextStyle(fontWeight: FontWeight.w700),
            ),
            onPressed: onUpdate,
            child: const Text('Update'),
          ),
          IconButton(
            tooltip: 'Not now',
            iconSize: 17,
            onPressed: onDismiss,
            icon: const Icon(Icons.close_rounded),
          ),
        ],
      ),
    );
  }
}
