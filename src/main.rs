use axum::{extract::State, response::{Html, IntoResponse}, routing::{get, post}, Json, Router};
use serde::{Deserialize, Serialize};
use std::{fs, net::SocketAddr, path::Path, sync::{Arc, Mutex}};
use uuid::Uuid;

const LOG_FILE: &str = "logs.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SetEntry {
    weight: f32,
    reps: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ExerciseLog {
    id: String,
    exercise: String,
    date: String,
    sets: Vec<SetEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct NewExerciseLog {
    exercise: String,
    date: String,
    sets: Vec<SetEntry>,
}

type Logs = Arc<Mutex<Vec<ExerciseLog>>>;

#[tokio::main]
async fn main() {
    let logs: Logs = Arc::new(Mutex::new(load_logs()));
    let app = Router::new()
        .route("/", get(index))
        .route("/api/logs", get(get_logs).post(add_log))
        .route("/api/logs/:id", axum::routing::put(edit_log).delete(delete_log))
        .with_state(logs);

    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    println!("Server running at http://{}/", addr);
    axum::serve(listener, app.into_make_service()).await.unwrap();
}

async fn index() -> impl IntoResponse {
    Html(INDEX_HTML)
}

async fn get_logs(State(logs): State<Logs>) -> impl IntoResponse {
    let logs = logs.lock().unwrap();
    Json(logs.clone())
}

async fn add_log(State(logs): State<Logs>, Json(new_log): Json<NewExerciseLog>) -> impl IntoResponse {
    let mut logs = logs.lock().unwrap();
    let log = ExerciseLog {
        id: Uuid::new_v4().to_string(),
        exercise: new_log.exercise,
        date: new_log.date,
        sets: new_log.sets,
    };
    logs.push(log);
    save_logs(&logs);
    axum::http::StatusCode::CREATED
}

async fn edit_log(
    State(logs): State<Logs>,
    axum::extract::Path(id): axum::extract::Path<String>,
    Json(update): Json<NewExerciseLog>,
) -> impl IntoResponse {
    let mut logs = logs.lock().unwrap();
    if let Some(log) = logs.iter_mut().find(|l| l.id == id) {
        log.exercise = update.exercise;
        log.date = update.date;
        log.sets = update.sets;
        save_logs(&logs);
        axum::http::StatusCode::OK
    } else {
        axum::http::StatusCode::NOT_FOUND
    }
}

async fn delete_log(
    State(logs): State<Logs>,
    axum::extract::Path(id): axum::extract::Path<String>,
) -> impl IntoResponse {
    let mut logs = logs.lock().unwrap();
    let len_before = logs.len();
    logs.retain(|l| l.id != id);
    if logs.len() < len_before {
        save_logs(&logs);
        axum::http::StatusCode::NO_CONTENT
    } else {
        axum::http::StatusCode::NOT_FOUND
    }
}

fn load_logs() -> Vec<ExerciseLog> {
    if Path::new(LOG_FILE).exists() {
        let data = fs::read_to_string(LOG_FILE).unwrap_or_default();
        serde_json::from_str(&data).unwrap_or_default()
    } else {
        Vec::new()
    }
}

fn save_logs(logs: &Vec<ExerciseLog>) {
    let _ = fs::write(LOG_FILE, serde_json::to_string_pretty(logs).unwrap());
}
const INDEX_HTML: &str = r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Lift Tracker</title>
    <style>
        body { font-family: Arial, sans-serif; margin: 2em; background: #f4f4f4; }
        h1 { color: #333; }
        form, table { background: #fff; padding: 1em; border-radius: 8px; box-shadow: 0 2px 8px #0001; }
        table { margin-top: 2em; width: 100%; border-collapse: collapse; }
        th, td { padding: 0.5em 1em; border-bottom: 1px solid #eee; }
        th { background: #f0f0f0; }
        input, select { padding: 0.5em; margin: 0.2em; }
        button { padding: 0.5em 1em; background: #007bff; color: #fff; border: none; border-radius: 4px; cursor: pointer; }
        button:hover { background: #0056b3; }
    </style>
</head>
<body>
    <h1>Lift Tracker</h1>
    <div>
        <button type="button" id="tab-logs" class="tab-btn active">Logs</button>
        <button type="button" id="tab-progress" class="tab-btn">Progress</button>
    </div>
    <div id="logs-section">
    <form id="log-form">
        <label for="date">Date:</label>
        <input type="date" id="exercise-date" required />
        <label for="exercise">Exercise:</label>
        <select id="exercise-select">
            <option value="">--Select--</option>
            <option>Bench Press</option>
            <option>Squat</option>
            <option>Deadlift</option>
            <option>Overhead Press</option>
            <option>Barbell Row</option>
            <option>Pull Up</option>
            <option>Chin Up</option>
            <option>Dumbbell Curl</option>
            <option>Tricep Extension</option>
            <option>Lat Pulldown</option>
            <option>Leg Press</option>
            <option>Leg Curl</option>
            <option>Leg Extension</option>
            <option>Calf Raise</option>
            <option>Incline Bench</option>
            <option>Decline Bench</option>
            <option>Face Pull</option>
            <option>Seated Row</option>
            <option>Hammer Curl</option>
            <option>Skullcrusher</option>
        </select>
        <input type="text" id="exercise-custom" placeholder="Or type exercise" />
        <div id="sets-container">
            <!-- Dynamic set rows go here -->
        </div>
        <button type="button" id="add-set">Add Set</button>
        <button type="submit">Log Exercise</button>
    </form>
    <h2>Logged Exercises</h2>
    <table id="logs-table">
        <thead>
            <tr>
                <th>Date</th>
                <th>Exercise</th>
                <th>Sets</th>
                <th>Actions</th>
            </tr>
        </thead>
        <tbody></tbody>
    </table>
    </div>
    <div id="progress-section" style="display:none">
        <h2>Progress</h2>
        <label for="progress-exercise">Exercise:</label>
        <select id="progress-exercise">
            <option value="">--Select--</option>
            <option>Bench Press</option>
            <option>Squat</option>
            <option>Deadlift</option>
            <option>Overhead Press</option>
            <option>Barbell Row</option>
            <option>Pull Up</option>
            <option>Chin Up</option>
            <option>Dumbbell Curl</option>
            <option>Tricep Extension</option>
            <option>Lat Pulldown</option>
            <option>Leg Press</option>
            <option>Leg Curl</option>
            <option>Leg Extension</option>
            <option>Calf Raise</option>
            <option>Incline Bench</option>
            <option>Decline Bench</option>
            <option>Face Pull</option>
            <option>Seated Row</option>
            <option>Hammer Curl</option>
            <option>Skullcrusher</option>
        </select>
        <canvas id="progress-chart" width="600" height="300"></canvas>
    </div>
    <script src="https://cdn.jsdelivr.net/npm/chart.js"></script>
    <script>
    // --- Tab Switcher ---
    document.getElementById('tab-logs').onclick = function() {
        document.getElementById('logs-section').style.display = '';
        document.getElementById('progress-section').style.display = 'none';
        this.classList.add('active');
        document.getElementById('tab-progress').classList.remove('active');
    };
    document.getElementById('tab-progress').onclick = function() {
        document.getElementById('logs-section').style.display = 'none';
        document.getElementById('progress-section').style.display = '';
        this.classList.add('active');
        document.getElementById('tab-logs').classList.remove('active');
        updateProgressChart();
    };

    // --- Progress Chart ---
    let progressChart;
    document.getElementById('progress-exercise').onchange = updateProgressChart;

    async function updateProgressChart() {
        const exercise = document.getElementById('progress-exercise').value;
        if (!exercise) {
            if (progressChart) progressChart.destroy();
            return;
        }
        const res = await fetch('/api/logs');
        const logs = await res.json();
        // Filter logs for selected exercise, group by date
        const filtered = logs.filter(l => l.exercise === exercise);
        // Group logs by date
        const dateMap = {};
        for (const log of filtered) {
            if (!dateMap[log.date]) dateMap[log.date] = [];
            dateMap[log.date].push(...log.sets);
        }
        const dates = Object.keys(dateMap).sort();
        const labels = dates;
        const data = dates.map(date => {
            const sets = dateMap[date];
            const totalWeight = sets.reduce((sum, s) => sum + (s.weight * s.reps), 0);
            const totalReps = sets.reduce((sum, s) => sum + s.reps, 0);
            return totalReps > 0 ? (totalWeight / totalReps) : 0;
        });
        const ctx = document.getElementById('progress-chart').getContext('2d');
        if (progressChart) progressChart.destroy();
        progressChart = new Chart(ctx, {
            type: 'line',
            data: {
                labels,
                datasets: [{
                    label: 'Weighted Average Weight (lbs)',
                    data,
                    borderColor: '#007bff',
                    backgroundColor: 'rgba(0,123,255,0.1)',
                    fill: true,
                    tension: 0.2
                }]
            },
            options: {
                scales: {
                    y: { beginAtZero: true, title: { display: true, text: 'Weight (lbs)' } },
                    x: { title: { display: true, text: 'Date' } }
                },
                plugins: {
                    tooltip: {
                        callbacks: {
                            label: function(context) {
                                return `Weighted Avg: ${context.parsed.y} lbs`;
                            }
                        }
                    }
                }
            }
        });
    }
    // --- Dynamic Sets UI ---
    function createSetRow(weight = '', reps = '') {
        const div = document.createElement('div');
        div.className = 'set-row';
        div.innerHTML = `
            <label>Weight (lbs): <input type="number" step="0.1" min="0" class="set-weight" value="${weight}"></label>
            <label>Reps: <input type="number" min="1" class="set-reps" value="${reps}"></label>
            <button type="button" class="remove-set">Remove</button>
        `;
        div.querySelector('.remove-set').onclick = () => div.remove();
        return div;
    }
    function addSetRow(weight = '', reps = '') {
        document.getElementById('sets-container').appendChild(createSetRow(weight, reps));
    }
    document.getElementById('add-set').onclick = () => addSetRow();
    // Add one set row by default
    addSetRow();

    // --- Form Submission ---
    document.getElementById('log-form').onsubmit = async (e) => {
        e.preventDefault();
        const exerciseSelect = document.getElementById('exercise-select');
        const custom = document.getElementById('exercise-custom').value.trim();
        const exercise = custom || exerciseSelect.value;
        if (!exercise) { alert('Please select or enter an exercise.'); return; }
        const date = document.getElementById('exercise-date').value;
        if (!date) { alert('Please select a date.'); return; }
        const setRows = document.querySelectorAll('#sets-container .set-row');
        const sets = Array.from(setRows).map(row => ({
            weight: parseFloat(row.querySelector('.set-weight').value) || 0,
            reps: parseInt(row.querySelector('.set-reps').value) || 0
        })).filter(set => set.reps > 0);
        if (sets.length === 0) { alert('Please add at least one set.'); return; }
        await fetch('/api/logs', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ exercise, date, sets })
        });
        document.getElementById('log-form').reset();
        document.getElementById('sets-container').innerHTML = '';
        addSetRow();
        // Reset date to today
        document.getElementById('exercise-date').value = (new Date()).toISOString().slice(0,10);
        loadLogs();
    };

    // --- Load and Display Logs ---
    async function loadLogs() {
        const res = await fetch('/api/logs');
        const logs = await res.json();
        const tbody = document.querySelector('#logs-table tbody');
        tbody.innerHTML = '';
        for (const log of logs) {
            const tr = document.createElement('tr');
            tr.innerHTML = `
                <td>${log.date || ''}</td>
                <td>${log.exercise}</td>
                <td>${log.sets.map(s => `${s.weight} x ${s.reps}`).join('<br>')}</td>
                <td><button data-id="${log.id}" class="delete-log">Delete</button></td>
            `;
            tr.querySelector('.delete-log').onclick = async () => {
                await fetch('/api/logs/' + log.id, { method: 'DELETE' });
                loadLogs();
            };
            tbody.appendChild(tr);
        }
    }
    // Set default date to today
    document.getElementById('exercise-date').value = (new Date()).toISOString().slice(0,10);
    loadLogs();
    </script>
</body>
</html>
"#;
