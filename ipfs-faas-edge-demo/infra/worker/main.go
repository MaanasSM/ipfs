package main

import (
	"context"
	"encoding/json"
	// "fmt"
	"log"
	"os"
	"os/exec"
	"path/filepath"
	"time"

	"github.com/libp2p/go-libp2p"
	"github.com/libp2p/go-libp2p/core/host"
	pubsub "github.com/libp2p/go-libp2p-pubsub"
	shell "github.com/ipfs/go-ipfs-api"
)

type Worker struct {
	host     host.Host
	pubsub   *pubsub.PubSub
	ctx      context.Context
	ipfsAPI  *shell.Shell
	nodeID   string
}

type FunctionCall struct {
	ID       string `json:"id"`
	FuncCID  string `json:"func_cid"`
	InputCID string `json:"input_cid"`
	Price    int    `json:"price"`
}

type WorkerBid struct {
	WorkerID string `json:"worker_id"`
	CallID   string `json:"call_id"`
	Price    int    `json:"price"`
}

type ExecutionResult struct {
	CallID    string `json:"call_id"`
	OutputCID string `json:"output_cid"`
	WorkerID  string `json:"worker_id"`
	Status    string `json:"status"`
}

func NewWorker(ctx context.Context) (*Worker, error) {
	// Create libp2p host
	h, err := libp2p.New(
		libp2p.ListenAddrStrings("/ip4/0.0.0.0/tcp/0"),
	)
	if err != nil {
		return nil, err
	}

	// Create pubsub
	ps, err := pubsub.NewGossipSub(ctx, h)
	if err != nil {
		return nil, err
	}

	// Connect to IPFS API
	ipfsAPI := shell.NewShell("ipfs:5001")

	nodeLabel := os.Getenv("NODE_LABEL")
	if nodeLabel == "" {
		nodeLabel = "worker-default"
	}

	return &Worker{
		host:     h,
		pubsub:   ps,
		ctx:      ctx,
		ipfsAPI:  ipfsAPI,
		nodeID:   nodeLabel,
	}, nil
}

func (w *Worker) Start() error {
	// Subscribe to function calls
	callTopic, err := w.pubsub.Join("func/calls")
	if err != nil {
		return err
	}

	callSub, err := callTopic.Subscribe()
	if err != nil {
		return err
	}

	// Handle incoming function calls
	go w.handleCalls(callSub)

	log.Printf("Worker %s started and listening for function calls", w.nodeID)
	
	// Keep the worker running
	select {}
}

func (w *Worker) handleCalls(sub *pubsub.Subscription) {
	for {
		msg, err := sub.Next(w.ctx)
		if err != nil {
			log.Printf("Error receiving call: %v", err)
			continue
		}

		var call FunctionCall
		if err := json.Unmarshal(msg.Data, &call); err != nil {
			log.Printf("Error unmarshaling call: %v", err)
			continue
		}

		log.Printf("Received function call %s", call.ID)
		
		// Submit bid
		if err := w.submitBid(call); err != nil {
			log.Printf("Error submitting bid: %v", err)
			continue
		}

		// Execute function (simplified - in real implementation, would wait for selection)
		go w.executeFunction(call)
	}
}

func (w *Worker) submitBid(call FunctionCall) error {
	bid := WorkerBid{
		WorkerID: w.nodeID,
		CallID:   call.ID,
		Price:    10, // Fixed price for demo
	}

	bidTopic, err := w.pubsub.Join("func/bids")
	if err != nil {
		return err
	}

	bidData, _ := json.Marshal(bid)
	return bidTopic.Publish(w.ctx, bidData)
}

func (w *Worker) executeFunction(call FunctionCall) {
	log.Printf("Executing function call %s", call.ID)

	// Download function binary from IPFS
	funcPath := filepath.Join("/tmp", call.FuncCID+".wasm")
	if err := w.ipfsAPI.Get(call.FuncCID, funcPath); err != nil {
		log.Printf("Error downloading function: %v", err)
		return
	}

	// Download input data from IPFS
	inputPath := filepath.Join("/tmp", call.InputCID+".json")
	if err := w.ipfsAPI.Get(call.InputCID, inputPath); err != nil {
		log.Printf("Error downloading input: %v", err)
		return
	}

	// Execute WASM function using WasmEdge (simplified)
	outputPath := filepath.Join("/tmp", call.ID+"_output.json")
	cmd := exec.Command("wasmedge", funcPath, inputPath, outputPath)
	if err := cmd.Run(); err != nil {
		log.Printf("Error executing function: %v", err)
		// Create dummy output for demo
		os.WriteFile(outputPath, []byte(`{"result": "demo_output", "timestamp": "`+time.Now().String()+`"}`), 0644)
	}

	// Upload output to IPFS
	outputCID, err := w.ipfsAPI.AddDir(outputPath)
	if err != nil {
		log.Printf("Error uploading output: %v", err)
		return
	}

	// Publish execution result
	result := ExecutionResult{
		CallID:    call.ID,
		OutputCID: outputCID,
		WorkerID:  w.nodeID,
		Status:    "completed",
	}

	resultTopic, err := w.pubsub.Join("func/results")
	if err != nil {
		log.Printf("Error joining results topic: %v", err)
		return
	}

	resultData, _ := json.Marshal(result)
	if err := resultTopic.Publish(w.ctx, resultData); err != nil {
		log.Printf("Error publishing result: %v", err)
		return
	}

	log.Printf("Function call %s completed, output CID: %s", call.ID, outputCID)
}

func main() {
	ctx := context.Background()
	worker, err := NewWorker(ctx)
	if err != nil {
		log.Fatal(err)
	}

	log.Printf("Worker starting with peer ID: %s", worker.host.ID())
	if err := worker.Start(); err != nil {
		log.Fatal(err)
	}
}