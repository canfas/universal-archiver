import 'package:flutter/material.dart';
import 'package:desktop_drop/desktop_drop.dart';
import 'package:file_picker/file_picker.dart';

void main() {
  runApp(const MyApp());
}

class MyApp extends StatelessWidget {
  const MyApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'Universal Archiver',
      theme: ThemeData.dark(),
      home: const HomePage(),
    );
  }
}

class HomePage extends StatefulWidget {
  const HomePage({super.key});

  @override
  State<HomePage> createState() => _HomePageState();
}

class _HomePageState extends State<HomePage> {
  final List<String> _droppedFiles = [];
  bool _dragging = false;

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('Universal Archiver')),
      body: DropTarget(
        onDragDone: (details) {
          setState(() {
            _droppedFiles.addAll(details.files.map((f) => f.path));
            _dragging = false;
          });
        },
        onDragEntered: (_) => setState(() => _dragging = true),
        onDragExited: (_) => setState(() => _dragging = false),
        child: Container(
          color: _dragging ? Colors.blue.withOpacity(0.2) : null,
          child: Center(
            child: Column(
              mainAxisAlignment: MainAxisAlignment.center,
              children: [
                const Icon(Icons.archive, size: 64),
                const SizedBox(height: 16),
                const Text('파일을 드래그하거나 선택하세요'),
                const SizedBox(height: 16),
                ElevatedButton(
                  onPressed: () async {
                    final result = await FilePicker.platform.pickFiles(allowMultiple: true);
                    if (result != null) {
                      setState(() {
                        _droppedFiles.addAll(result.paths.whereType<String>());
                      });
                    }
                  },
                  child: const Text('파일 선택'),
                ),
                if (_droppedFiles.isNotEmpty)
                  Expanded(
                    child: ListView(
                      children: _droppedFiles.map((f) => ListTile(title: Text(f))).toList(),
                    ),
                  ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}
