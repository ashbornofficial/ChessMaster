import 'package:flutter/material.dart';
import '../pilot_controller.dart';
import 'mini_board.dart';

/// Built-in local sparring board: analyze or spar directly against Stockfish
/// or Maia without opening any browser.
class SparringBoardDialog extends StatefulWidget {
  final PilotController controller;
  const SparringBoardDialog({super.key, required this.controller});

  @override
  State<SparringBoardDialog> createState() => _SparringBoardDialogState();
}

class _SparringBoardDialogState extends State<SparringBoardDialog> {
  static const _startFen =
      'rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1';
  late final TextEditingController _fenCtrl = TextEditingController(
    text: (widget.controller.state?['confirmed_fen'] as String?) ?? _startFen,
  );
  String? bestMove;
  String? evalText;
  String? error;
  bool thinking = false;

  @override
  void dispose() {
    _fenCtrl.dispose();
    super.dispose();
  }

  Future<void> _analyze() async {
    setState(() {
      thinking = true;
      error = null;
    });
    try {
      widget.controller.command('analyze', {'fen': _fenCtrl.text.trim()});
      await Future<void>.delayed(const Duration(milliseconds: 600));
      final analysis = widget.controller.state?['analysis'] as Map?;
      if (mounted) {
        setState(() {
          bestMove = analysis?['best_move'] as String?;
          final score = analysis?['score'] as Map?;
          evalText = score == null
              ? null
              : score['kind'] == 'mate'
              ? 'M${score['value']}'
              : ((score['value'] as num) / 100.0).toStringAsFixed(2);
        });
      }
    } catch (e) {
      if (mounted) setState(() => error = '$e');
    } finally {
      if (mounted) setState(() => thinking = false);
    }
  }

  @override
  Widget build(BuildContext context) => AlertDialog(
    title: const Text('Local Sparring & FEN Lab'),
    scrollable: true,
    content: SizedBox(
      width: 300,
      child: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          MiniBoard(
            fen: _fenCtrl.text.trim(),
            size: 224,
            arrows: [
              if (bestMove != null)
                BoardArrow(uci: bestMove!, color: const Color(0xff4caf50)),
            ],
          ),
          const SizedBox(height: 10),
          TextField(
            controller: _fenCtrl,
            decoration: const InputDecoration(
              labelText: 'FEN Position',
              border: OutlineInputBorder(),
              isDense: true,
            ),
            onChanged: (_) => setState(() {}),
          ),
          if (bestMove != null || evalText != null) ...[
            const SizedBox(height: 8),
            Text(
              'Best: ${bestMove ?? '—'}  ·  Eval: ${evalText ?? '—'}',
              textAlign: TextAlign.center,
              style: const TextStyle(
                fontWeight: FontWeight.w600,
                color: Color(0xff81c784),
              ),
            ),
          ],
          if (error != null) ...[
            const SizedBox(height: 6),
            Text(error!, style: const TextStyle(color: Colors.redAccent)),
          ],
        ],
      ),
    ),
    actions: [
      TextButton(
        onPressed: () => setState(() {
          _fenCtrl.text = _startFen;
          bestMove = null;
          evalText = null;
        }),
        child: const Text('Reset'),
      ),
      FilledButton(
        onPressed: thinking ? null : _analyze,
        child: Text(thinking ? 'Thinking...' : 'Analyze'),
      ),
      TextButton(
        onPressed: () => Navigator.of(context).pop(),
        child: const Text('Close'),
      ),
    ],
  );
}
