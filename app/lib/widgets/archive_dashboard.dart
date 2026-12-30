import 'package:flutter/material.dart';
import '../pilot_controller.dart';
import 'theme.dart';

/// Studio-styled local JSONL game archive & weakness dashboard.
class ArchiveDashboardDialog extends StatelessWidget {
  final PilotController controller;
  const ArchiveDashboardDialog({super.key, required this.controller});

  Widget _statBox(String label, String value, Color accent, ChessPalette p) =>
      Expanded(
        child: Container(
          padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 10),
          decoration: BoxDecoration(
            color: p.canvas.withValues(alpha: 0.65),
            borderRadius: BorderRadius.circular(10),
            border: Border.all(color: p.border),
          ),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(
                label,
                style: const TextStyle(fontSize: 10, color: Colors.white54),
              ),
              const SizedBox(height: 3),
              Text(
                value,
                style: TextStyle(
                  fontSize: 15,
                  fontWeight: FontWeight.w800,
                  fontFamily: 'monospace',
                  color: accent,
                ),
              ),
            ],
          ),
        ),
      );

  @override
  Widget build(BuildContext context) {
    final p = ChessPalette.of(context);
    return AlertDialog(
      title: Row(
        children: [
          Icon(Icons.bar_chart_rounded, color: p.accent, size: 20),
          const SizedBox(width: 8),
          const Expanded(child: Text('Game Archive & Stats')),
        ],
      ),
      content: SizedBox(
        width: 340,
        child: FutureBuilder<Map<String, dynamic>>(
          future: controller.archiveSummary(),
          builder: (context, snapshot) {
            if (snapshot.hasError) return Text('${snapshot.error}');
            final data = snapshot.data;
            if (data == null) {
              return const Center(
                child: Padding(
                  padding: EdgeInsets.all(24),
                  child: CircularProgressIndicator(),
                ),
              );
            }
            final games = (data['games'] as num?)?.toInt() ?? 0;
            final openings = (data['openings'] as List?) ?? const [];
            final phase = data['phase_accuracy'] as Map? ?? const {};
            String fmt(Object? v) =>
                v is num ? '${v.toStringAsFixed(0)}%' : '—';
            return SingleChildScrollView(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  Row(
                    children: [
                      _statBox('GAMES', '$games', Colors.white, p),
                      const SizedBox(width: 6),
                      _statBox(
                        'OPENING',
                        fmt(phase['opening']),
                        p.accent,
                        p,
                      ),
                      const SizedBox(width: 6),
                      _statBox(
                        'MIDDLE',
                        fmt(phase['middlegame']),
                        p.maia,
                        p,
                      ),
                      const SizedBox(width: 6),
                      _statBox('END', fmt(phase['endgame']), p.info, p),
                    ],
                  ),
                  const Divider(height: 22),
                  const Text(
                    'OPENINGS WIN RATE',
                    style: TextStyle(
                      fontSize: 10,
                      fontWeight: FontWeight.w700,
                      letterSpacing: 0.8,
                      color: Colors.white54,
                    ),
                  ),
                  const SizedBox(height: 8),
                  if (openings.isEmpty)
                    Container(
                      padding: const EdgeInsets.all(14),
                      decoration: BoxDecoration(
                        color: p.canvas.withValues(alpha: 0.5),
                        borderRadius: BorderRadius.circular(10),
                        border: Border.all(color: p.border),
                      ),
                      child: const Text(
                        'Finish a game to start tracking opening win rates and phase accuracy.',
                        style: TextStyle(fontSize: 12, color: Colors.white54),
                      ),
                    )
                  else
                    for (final op in openings.take(10))
                      Padding(
                        padding: const EdgeInsets.only(bottom: 8),
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.stretch,
                          children: [
                            Row(
                              children: [
                                Expanded(
                                  child: Text(
                                    '${(op as Map)['name']}',
                                    overflow: TextOverflow.ellipsis,
                                    style: const TextStyle(
                                      fontSize: 12,
                                      fontWeight: FontWeight.w600,
                                    ),
                                  ),
                                ),
                                Text(
                                  '${op['played']}g · ${(op['win_rate'] as num).toStringAsFixed(0)}%',
                                  style: TextStyle(
                                    fontSize: 11,
                                    fontWeight: FontWeight.w700,
                                    fontFamily: 'monospace',
                                    color: p.accent,
                                  ),
                                ),
                              ],
                            ),
                            const SizedBox(height: 4),
                            ClipRRect(
                              borderRadius: BorderRadius.circular(3),
                              child: LinearProgressIndicator(
                                minHeight: 5,
                                value: ((op['win_rate'] as num) / 100.0).clamp(
                                  0.0,
                                  1.0,
                                ),
                                backgroundColor: p.surfaceElevated,
                                color: p.accent,
                              ),
                            ),
                          ],
                        ),
                      ),
                ],
              ),
            );
          },
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.of(context).pop(),
          child: const Text('Close'),
        ),
      ],
    );
  }
}
