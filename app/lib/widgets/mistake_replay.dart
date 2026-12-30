import 'package:flutter/material.dart';
import 'studio_components.dart';
import 'theme.dart';

/// Interactive "Find the Better Move" mistake replay trainer.
class MistakeReplayDialog extends StatefulWidget {
  final List<Map<String, dynamic>> history;
  final String? bestMoveHint;
  const MistakeReplayDialog({
    super.key,
    required this.history,
    this.bestMoveHint,
  });

  @override
  State<MistakeReplayDialog> createState() => _MistakeReplayDialogState();
}

class _MistakeReplayDialogState extends State<MistakeReplayDialog> {
  final TextEditingController _input = TextEditingController();
  int index = 0;
  String? feedback;
  bool solved = false;
  bool reveal = false;

  List<Map<String, dynamic>> get mistakes => widget.history
      .where(
        (m) =>
            m['class'] == 'blunder' ||
            m['class'] == 'mistake' ||
            m['class'] == 'inaccuracy',
      )
      .toList();

  @override
  void dispose() {
    _input.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final p = ChessPalette.of(context);
    final items = mistakes;
    return AlertDialog(
      title: Row(
        children: [
          Icon(Icons.replay_rounded, color: p.maia, size: 20),
          const SizedBox(width: 8),
          const Expanded(child: Text('Find the Better Move')),
        ],
      ),
      content: SizedBox(
        width: 320,
        child: items.isEmpty
            ? Container(
                padding: const EdgeInsets.all(14),
                decoration: BoxDecoration(
                  color: p.accentSoft,
                  borderRadius: BorderRadius.circular(10),
                  border: Border.all(color: p.accent.withValues(alpha: 0.35)),
                ),
                child: const Text(
                  'No mistakes or blunders recorded in this game yet — sharp play!',
                  style: TextStyle(fontSize: 12.5),
                ),
              )
            : Column(
                mainAxisSize: MainAxisSize.min,
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  Row(
                    children: [
                      MetricPill(
                        '${index + 1} / ${items.length}',
                        color: p.info,
                      ),
                      const SizedBox(width: 6),
                      MetricPill(
                        'Ply ${items[index]['ply']}',
                        color: Colors.white70,
                      ),
                      const SizedBox(width: 6),
                      MetricPill(
                        '${items[index]['class']}'.toUpperCase(),
                        color: items[index]['class'] == 'blunder'
                            ? p.threat
                            : p.maia,
                      ),
                    ],
                  ),
                  const SizedBox(height: 10),
                  Container(
                    padding: const EdgeInsets.all(10),
                    decoration: BoxDecoration(
                      color: p.canvas.withValues(alpha: 0.65),
                      borderRadius: BorderRadius.circular(10),
                      border: Border.all(color: p.border),
                    ),
                    child: Text(
                      'Played move: ${items[index]['move']}',
                      style: TextStyle(
                        fontWeight: FontWeight.w700,
                        fontFamily: 'monospace',
                        color: p.maia,
                      ),
                    ),
                  ),
                  const SizedBox(height: 10),
                  TextField(
                    controller: _input,
                    decoration: const InputDecoration(
                      labelText: 'Try a better move (UCI, e.g. g1f3)',
                      border: OutlineInputBorder(),
                      isDense: true,
                    ),
                  ),
                  if (feedback != null) ...[
                    const SizedBox(height: 8),
                    Text(
                      feedback!,
                      style: TextStyle(
                        fontSize: 12,
                        fontWeight: FontWeight.w600,
                        color: solved ? p.accent : p.maia,
                      ),
                    ),
                  ],
                  if (reveal && widget.bestMoveHint != null) ...[
                    const SizedBox(height: 6),
                    Container(
                      padding: const EdgeInsets.all(8),
                      decoration: BoxDecoration(
                        color: p.info.withValues(alpha: 0.12),
                        borderRadius: BorderRadius.circular(8),
                        border: Border.all(
                          color: p.info.withValues(alpha: 0.35),
                        ),
                      ),
                      child: Text(
                        'Engine top choice: ${widget.bestMoveHint}',
                        style: TextStyle(
                          fontSize: 12,
                          fontWeight: FontWeight.w700,
                          fontFamily: 'monospace',
                          color: p.info,
                        ),
                      ),
                    ),
                  ],
                  const SizedBox(height: 12),
                  Wrap(
                    spacing: 8,
                    runSpacing: 6,
                    children: [
                      FilledButton(
                        onPressed: () {
                          final attempt = _input.text.trim().toLowerCase();
                          if (attempt.length < 4) {
                            setState(() {
                              solved = false;
                              feedback =
                                  'Enter a 4-character UCI move like e2e4.';
                            });
                            return;
                          }
                          final match =
                              widget.bestMoveHint != null &&
                              attempt == widget.bestMoveHint!.toLowerCase();
                          setState(() {
                            solved = match;
                            feedback = match
                                ? 'Solved! You found the engine move.'
                                : 'Close — compare with the revealed hint.';
                          });
                        },
                        child: const Text('Check'),
                      ),
                      OutlinedButton(
                        onPressed: () => setState(() => reveal = true),
                        child: const Text('Reveal'),
                      ),
                      if (index + 1 < items.length)
                        TextButton(
                          onPressed: () => setState(() {
                            index++;
                            _input.clear();
                            feedback = null;
                            solved = false;
                            reveal = false;
                          }),
                          child: const Text('Next'),
                        ),
                    ],
                  ),
                ],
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
