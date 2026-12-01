import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

ApplicationWindow {
    visible: true
    width: 1280
    height: 760
    title: "car-obd-reader"
    color: "#10141b"

    header: ToolBar {
        RowLayout {
            anchors.fill: parent
            anchors.leftMargin: 12
            anchors.rightMargin: 12
            spacing: 12

            Label {
                text: "OBD-II Monitor"
                font.bold: true
                color: "white"
            }

            ComboBox {
                model: ["USB ELM", "Bluetooth ELM"]
                Layout.preferredWidth: 150
            }

            Button { text: "Connect" }
            Button { text: "Pause" }
            Button { text: "Clear" }

            Item { Layout.fillWidth: true }

            Label {
                text: "Receive-only alpha"
                color: "#9aa7b8"
            }
        }
    }

    SplitView {
        anchors.fill: parent
        anchors.margins: 12
        orientation: Qt.Horizontal

        Frame {
            SplitView.fillWidth: true
            SplitView.fillHeight: true

            ColumnLayout {
                anchors.fill: parent
                spacing: 8

                Label {
                    text: "Captured CAN frames"
                    font.pixelSize: 18
                    color: "white"
                }

                TextField {
                    Layout.fillWidth: true
                    placeholderText: "Filter by identifier or data..."
                }

                TableView {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    clip: true
                    model: ListModel {
                        ListElement { timestamp: "—"; identifier: "—"; dlc: "—"; payload: "Connect an ELM device to begin receiving frames" }
                    }
                    delegate: Rectangle {
                        required property string timestamp
                        required property string identifier
                        required property string dlc
                        required property string payload
                        implicitHeight: 34
                        color: index % 2 ? "#171d27" : "#1d2530"
                        RowLayout {
                            anchors.fill: parent
                            anchors.margins: 8
                            Label { text: timestamp; color: "#9aa7b8"; Layout.preferredWidth: 110 }
                            Label { text: identifier; color: "#7dd3fc"; Layout.preferredWidth: 90 }
                            Label { text: dlc; color: "#d1d5db"; Layout.preferredWidth: 45 }
                            Label { text: payload; color: "white"; Layout.fillWidth: true }
                        }
                    }
                }
            }
        }

        Frame {
            SplitView.preferredWidth: 300
            ColumnLayout {
                anchors.fill: parent
                Label { text: "Frame details"; font.pixelSize: 18; color: "white" }
                Label { text: "Select a frame to inspect bytes and timing."; color: "#9aa7b8"; wrapMode: Text.WordWrap; Layout.fillWidth: true }
                Item { Layout.fillHeight: true }
                Label { text: "No frame selected"; color: "#6b7280" }
            }
        }
    }
}
